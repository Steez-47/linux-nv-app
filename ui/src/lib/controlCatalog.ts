import type { Control, Json, SelectOption } from './types'

export type ControlRisk = 'safe' | 'moderate' | 'caution'

export type CategoryIconName =
  | 'sparkles'
  | 'layers'
  | 'gauge'
  | 'terminal'
  | 'cpu'
  | 'zap'
  | 'flame'
  | 'fan'
  | 'monitor'
  | 'sliders'
  | 'wrench'

export interface CategoryMeta {
  id: string
  label: string
  shortLabel?: string
  description: string
  icon: CategoryIconName
  order: number
}

export interface FeatureGroupMeta {
  id: string
  title: string
  category: string
  masterControlId?: string
  childControlIds: string[]
  summary: string
  /** Optional hint shown when the master control is turned off */
  inactiveHint?: string
  /** Optional preset cheat sheet for DLSS model selectors */
  showDlssPresetGuide?: boolean
  order: number
}

export interface ControlGuide {
  /** Override/clarify category placement */
  category: string
  /** Crisp 1-sentence plain-English summary shown directly on the card */
  summary: string
  /** Deeper plain-English explanation shown in the expandable guide */
  whatItDoes: string
  /** Practical recommendation / when to enable */
  whenToUse: string
  /** Optional caveat, conflict, or hardware requirement */
  caveat?: string
  /** Under-the-hood env var(s) or backend mechanism */
  mechanism?: string
  /** Quick impact tags */
  tags?: string[]
  /** Safety indicator (mainly for GPU hardware tuning) */
  risk?: ControlRisk
  /** Search keywords for instant discovery */
  keywords?: string[]
  /** Optional option-level descriptions keyed by JSON.stringify(opt.value) or string value */
  optionHints?: Record<string, string>
  /** Optional parent control id if nested */
  parentId?: string
}

// ── Profile (Global & Per-Game) Categories ──────────────────────────────────

export const PROFILE_CATEGORIES: Record<string, CategoryMeta> = {
  'dlss-upscaling': {
    id: 'dlss-upscaling',
    label: 'DLSS Upscaling',
    description:
      'Override the DLSS neural model and internal render resolution for Super Resolution and Ray Reconstruction.',
    icon: 'sparkles',
    order: 1,
  },
  'frame-gen': {
    id: 'frame-gen',
    label: 'Frame Generation',
    description:
      'Generate extra AI frames to boost smoothness. Choose either DLSS Frame Generation or driver-level Smooth Motion — never both at once.',
    icon: 'layers',
    order: 2,
  },
  performance: {
    id: 'performance',
    label: 'Latency & Pacing',
    description:
      'Control input responsiveness, frame rate caps, and shader caching for smoother frame delivery.',
    icon: 'gauge',
    order: 3,
  },
  wrappers: {
    id: 'wrappers',
    label: 'Launch Wrappers',
    description:
      'Chain Linux gaming tools in front of the game command for CPU boosting, performance HUDs, or micro-compositing.',
    icon: 'terminal',
    order: 4,
  },
  proton: {
    id: 'proton',
    label: 'Proton & Libraries',
    description:
      'Manage automatic DLSS library updates, on-screen diagnostics, HDR, Wayland, and advanced Proton runtime flags.',
    icon: 'cpu',
    order: 5,
  },
}

// ── GPU Hardware Tuning Categories ──────────────────────────────────────────

export const GPU_CATEGORIES: Record<string, CategoryMeta> = {
  power: {
    id: 'power',
    label: 'Power & Performance',
    description:
      'Control maximum board power draw and how aggressively the GPU boosts clocks under load.',
    icon: 'zap',
    order: 1,
  },
  clocks: {
    id: 'clocks',
    label: 'Clocks & Overclocking',
    description:
      'Shift GPU core and memory boost curves or cap maximum frequency for undervolting. Adjust gradually and test stability.',
    icon: 'flame',
    order: 2,
  },
  cooling: {
    id: 'cooling',
    label: 'Cooling & Fans',
    description:
      'Keep the built-in automatic fan curve or lock fans to a fixed target speed while monitoring temperatures.',
    icon: 'fan',
    order: 3,
  },
  display: {
    id: 'display',
    label: 'Display (X11)',
    description:
      'Color vibrance and display sharpening via nvidia-settings. These controls require an X11 session and are unavailable on Wayland.',
    icon: 'monitor',
    order: 4,
  },
}

// ── Master-Child Feature Groups ─────────────────────────────────────────────

export const FEATURE_GROUPS: FeatureGroupMeta[] = [
  {
    id: 'feat-dlss-sr',
    title: 'DLSS Super Resolution',
    category: 'dlss-upscaling',
    masterControlId: 'dlss.sr.override',
    childControlIds: ['dlss.sr.preset', 'dlss.sr.mode', 'dlss.sr.scale'],
    summary:
      'Renders the game internally at a lower resolution and uses Tensor Cores to upscale cleanly. Turn on Override to force a newer AI model or resolution scale.',
    inactiveHint:
      'Override is off — games use their built-in DLSS model and in-game quality setting.',
    showDlssPresetGuide: true,
    order: 1,
  },
  {
    id: 'feat-dlss-rr',
    title: 'DLSS Ray Reconstruction',
    category: 'dlss-upscaling',
    masterControlId: 'dlss.rr.override',
    childControlIds: ['dlss.rr.preset', 'dlss.rr.mode'],
    summary:
      'Replaces traditional ray-tracing denoisers with an NVIDIA AI denoiser for cleaner reflections, shadows, and global illumination in ray-traced games.',
    inactiveHint:
      'Override is off — supported ray-traced games use their built-in denoiser model.',
    order: 2,
  },
  {
    id: 'feat-dlss-fg',
    title: 'DLSS Frame Generation',
    category: 'frame-gen',
    masterControlId: 'dlss.fg.override',
    childControlIds: ['dlss.fg.preset', 'dlss.fg.multiFrame', 'dlss.fg.mode', 'dlss.fg.dynamicTarget'],
    summary:
      'Overrides DLSS Frame Generation in titles that natively support it, including Multi Frame Generation (3×–6×) on RTX 50 Series GPUs.',
    inactiveHint:
      'Override is off — games control Frame Generation through their own video settings.',
    order: 1,
  },
  {
    id: 'feat-gamescope',
    title: 'Gamescope Micro-Compositor',
    category: 'wrappers',
    masterControlId: 'wrap.gamescope',
    childControlIds: ['wrap.gamescopeArgs'],
    summary:
      'Runs the game inside Valve’s isolated Wayland micro-compositor for custom resolutions, HDR passthrough, or upscaling.',
    inactiveHint: 'Enable Gamescope above to pass custom compositor arguments.',
    order: 3,
  },
  {
    id: 'feat-cooling',
    title: 'Fan Speed Control',
    category: 'cooling',
    masterControlId: 'gpu.fanMode',
    childControlIds: ['gpu.fanSpeed'],
    summary:
      'Switch between the GPU’s built-in automatic thermal fan curve and a fixed manual fan speed.',
    inactiveHint: 'Fans are running on the automatic VBIOS thermal curve. Switch to Manual to set a fixed speed.',
    order: 1,
  },
]

// ── Shared Option Descriptions ──────────────────────────────────────────────

const DLSS_PRESET_HINTS: Record<string, string> = {
  default: 'Use whichever preset the game developers selected',
  render_preset_latest: 'Always picks NVIDIA’s newest Transformer model (DLSS 4.5+) — best for most games',
  render_preset_k: '2nd-gen Transformer — sharp detail with dramatically reduced ghosting',
  render_preset_l: 'Transformer variant tuned for crisp edges and experimental sharpness',
  render_preset_m: 'Transformer variant tuned for fast camera & object motion clarity',
  render_preset_j: '1st-gen Transformer model (original DLSS 4 release)',
  render_preset_e: 'Latest CNN model — slightly lighter GPU cost, balanced stability',
  render_preset_c: 'CNN model tuned for fast-paced games with quick motion',
  render_preset_d: 'CNN model tuned for stable fine textures',
  render_preset_f: 'CNN model originally used for Ultra Performance / DLAA',
}

const DLSS_MODE_HINTS: Record<string, string> = {
  default: 'Respect the DLSS quality setting chosen inside the game menu',
  dlaa: '100% native resolution + AI anti-aliasing (sharpest image, highest GPU load)',
  quality: '67% internal resolution — best balance of crisp visuals and extra FPS',
  balanced: '58% internal resolution — strong FPS boost with solid image quality',
  performance: '50% internal resolution — great for 4K displays or heavy ray tracing',
  ultra_performance: '33% internal resolution — maximum frame rate, softer detail',
  custom: 'Pick an exact internal render scale between 33% and 100% below',
}

const FG_MODE_HINTS: Record<string, string> = {
  default: 'Let the game decide how Frame Generation runs',
  on: 'Force Frame Generation enabled',
  off: 'Force Frame Generation disabled',
  auto: 'Let the driver decide automatically',
  dynamic: 'Dynamically adjusts frame generation to hit your target FPS',
}

const MFG_HINTS: Record<string, string> = {
  '0': 'Use the game’s built-in Frame Generation multiplier',
  '1': '2× output (1 generated frame per rendered frame) — works on RTX 40 & 50',
  '2': '3× output (2 generated frames per rendered frame) — requires RTX 50 Series',
  '3': '4× output (3 generated frames per rendered frame) — requires RTX 50 Series',
  '4': '5× output (4 generated frames per rendered frame) — requires RTX 50 Series',
  '5': '6× output (5 generated frames per rendered frame) — requires RTX 50 Series',
}

// ── Control Knowledge Registry ──────────────────────────────────────────────

export const CONTROL_GUIDES: Record<string, ControlGuide> = {
  // Super Resolution
  'dlss.sr.override': {
    category: 'dlss-upscaling',
    summary: 'Master switch that lets the NVIDIA driver override the game’s DLSS upscaler.',
    whatItDoes:
      'Tells DXVK-NVAPI to intercept DLSS Super Resolution calls at game launch so your chosen Model Preset and Quality Mode replace the game’s defaults.',
    whenToUse:
      'Turn on if you want older DLSS 2/3 games to automatically upgrade to the newer DLSS 4 / 4.5 Transformer model.',
    caveat: 'Only applies to Proton/Wine games launched through nv-control-run.',
    mechanism: 'DXVK_NVAPI_DRS_NGX_DLSS_SR_OVERRIDE=on',
    tags: ['Visual quality', 'Master switch'],
    keywords: ['dlss', 'upscaling', 'transformer', 'ghosting', 'sharpness', 'super resolution', 'sr'],
  },
  'dlss.sr.preset': {
    category: 'dlss-upscaling',
    parentId: 'dlss.sr.override',
    summary: 'Which neural network model DLSS uses to reconstruct each frame.',
    whatItDoes:
      'Newer Transformer presets (Latest, K, L, M) use an attention-based AI model that produces far less ghosting, sharper foliage/fences, and cleaner thin geometry than older CNN presets (E, C).',
    whenToUse:
      'Choose “Latest / Recommended” for almost every game, or “Preset K” if you want locked 2nd-gen Transformer stability. Drop to Preset E only if a specific title loses too much FPS on Transformer.',
    caveat: 'Transformer models cost slightly more GPU frame time than older CNN presets on RTX 20/30 cards.',
    mechanism: 'DXVK_NVAPI_DRS_NGX_DLSS_SR_OVERRIDE_RENDER_PRESET_SELECTION',
    tags: ['Visual quality'],
    keywords: ['preset', 'transformer', 'cnn', 'model', 'k', 'l', 'm', 'e', 'ghosting', 'dlss 4'],
    optionHints: DLSS_PRESET_HINTS,
  },
  'dlss.sr.mode': {
    category: 'dlss-upscaling',
    parentId: 'dlss.sr.override',
    summary: 'Forces a specific internal render resolution instead of the game’s menu choice.',
    whatItDoes:
      'Overrides how much lower than your monitor resolution the game renders before upscaling — or forces DLAA (100% native resolution with DLSS anti-aliasing).',
    whenToUse:
      'Leave on “App default” if you prefer picking Quality/Balanced inside each game. Pick “DLAA” for older games where you have extra GPU headroom and want razor-sharp anti-aliasing.',
    mechanism: 'DXVK_NVAPI_DRS_NGX_DLSS_SR_MODE (+ NGX_DLAA_OVERRIDE for DLAA)',
    tags: ['Visual quality', 'FPS'],
    keywords: ['quality', 'balanced', 'performance', 'dlaa', 'resolution', 'scale', 'fps'],
    optionHints: DLSS_MODE_HINTS,
  },
  'dlss.sr.scale': {
    category: 'dlss-upscaling',
    parentId: 'dlss.sr.override',
    summary: 'Exact internal render resolution percentage (only active when Quality mode is Custom).',
    whatItDoes:
      'Lets you dial in any render ratio between 33% (Ultra Performance) and 100% (native) — for example, 75% or 80% for an “Ultra Quality” look between Quality (67%) and DLAA (100%).',
    whenToUse: 'Use when Quality (67%) looks slightly soft but native DLAA (100%) is too heavy.',
    mechanism: 'DXVK_NVAPI_DRS_NGX_DLSS_SR_OVERRIDE_SCALING_RATIO',
    tags: ['Visual quality', 'FPS'],
    keywords: ['scale', 'ratio', 'percentage', 'ultra quality', 'resolution'],
  },

  // Ray Reconstruction
  'dlss.rr.override': {
    category: 'dlss-upscaling',
    summary: 'Master switch to override the AI denoiser used in ray-traced / path-traced games.',
    whatItDoes:
      'Forces the NVIDIA driver to swap in your selected Ray Reconstruction neural model whenever a game enables DLSS Ray Reconstruction.',
    whenToUse:
      'Enable for heavy ray-traced or path-traced titles (like Cyberpunk 2077 or Alan Wake 2) to get the newest Transformer denoiser.',
    caveat: 'Only affects games that already support DLSS Ray Reconstruction.',
    mechanism: 'DXVK_NVAPI_DRS_NGX_DLSS_RR_OVERRIDE=on',
    tags: ['Ray tracing', 'Master switch'],
    keywords: ['ray tracing', 'path tracing', 'denoiser', 'reflections', 'rr'],
  },
  'dlss.rr.preset': {
    category: 'dlss-upscaling',
    parentId: 'dlss.rr.override',
    summary: 'Neural denoiser model preset for Ray Reconstruction.',
    whatItDoes:
      'Controls which Ray Reconstruction model cleans up ray-traced lighting, shadows, and reflections. Newer Transformer presets reduce oil-painting smearing on faces and foliage.',
    whenToUse: 'Pick “Latest / Recommended” when Ray Reconstruction override is enabled.',
    mechanism: 'DXVK_NVAPI_DRS_NGX_DLSS_RR_OVERRIDE_RENDER_PRESET_SELECTION',
    tags: ['Ray tracing'],
    keywords: ['rr', 'preset', 'denoiser', 'ray tracing', 'transformer'],
    optionHints: DLSS_PRESET_HINTS,
  },
  'dlss.rr.mode': {
    category: 'dlss-upscaling',
    parentId: 'dlss.rr.override',
    summary: 'Forces the internal scaling quality used alongside Ray Reconstruction.',
    whatItDoes: 'Overrides the scaling mode specifically when Ray Reconstruction is active.',
    whenToUse: 'Usually best left on “App default” so it follows your in-game or Super Resolution mode.',
    mechanism: 'DXVK_NVAPI_DRS_NGX_DLSS_RR_MODE',
    tags: ['Ray tracing', 'FPS'],
    keywords: ['rr', 'quality', 'mode', 'ray tracing'],
    optionHints: DLSS_MODE_HINTS,
  },

  // Frame Generation
  'dlss.fg.override': {
    category: 'frame-gen',
    summary: 'Master switch to override NVIDIA DLSS Frame Generation in supported games.',
    whatItDoes:
      'Enables driver-side overrides for DLSS Frame Generation (model preset, multiplier, and mode) in games with native DLSS 3/4 Frame Generation support.',
    whenToUse:
      'Turn on if you want to upgrade a game’s Frame Generation model or force Multi Frame Generation on RTX 50 cards.',
    caveat: 'Never combine with Smooth Motion — both inject generated frames and will conflict.',
    mechanism: 'DXVK_NVAPI_DRS_NGX_DLSS_FG_OVERRIDE=on',
    tags: ['FPS', 'Master switch'],
    keywords: ['frame generation', 'fg', 'dlss 3', 'dlss 4', 'fps', 'smoothness'],
  },
  'dlss.fg.preset': {
    category: 'frame-gen',
    parentId: 'dlss.fg.override',
    summary: 'Selects which AI optical-flow model generates intermediate frames.',
    whatItDoes:
      'Newer DLSS Frame Generation models reduce HUD distortion, lower VRAM usage, and deliver smoother frame pacing.',
    whenToUse: 'Set to “Latest / Recommended” when overriding Frame Generation.',
    mechanism: 'DXVK_NVAPI_DRS_NGX_DLSS_FG_OVERRIDE_RENDER_PRESET_SELECTION',
    tags: ['FPS', 'Visual quality'],
    keywords: ['fg', 'preset', 'frame gen', 'model'],
    optionHints: DLSS_PRESET_HINTS,
  },
  'dlss.fg.multiFrame': {
    category: 'frame-gen',
    parentId: 'dlss.fg.override',
    summary: 'How many total frames to output per traditionally rendered frame (2× on RTX 40, up to 6× on RTX 50).',
    whatItDoes:
      '2× inserts 1 AI frame between every real frame. 3×–6× inserts multiple AI frames to saturate 240Hz+ monitors on GeForce RTX 50 Series GPUs.',
    whenToUse:
      'Use “App controlled” or “2×” on RTX 40 GPUs. On RTX 50 GPUs with high-refresh displays, 3× or 4× works best when base FPS is already 60+.',
    caveat: 'Higher multipliers increase smoothness but do not reduce input latency; keep base FPS comfortable.',
    mechanism: 'DXVK_NVAPI_DRS_NGX_DLSSG_MULTI_FRAME_COUNT',
    tags: ['FPS', 'RTX 50'],
    keywords: ['mfg', 'multi frame', '2x', '3x', '4x', 'rtx 50', 'refresh rate'],
    optionHints: MFG_HINTS,
  },
  'dlss.fg.mode': {
    category: 'frame-gen',
    parentId: 'dlss.fg.override',
    summary: 'Controls whether Frame Generation is fixed On/Off, Auto, or Dynamic.',
    whatItDoes:
      'Lets the driver force Frame Generation state or dynamically toggle/scale it to match a target frame rate.',
    whenToUse: 'Leave on “App default” unless testing Dynamic Frame Generation.',
    mechanism: 'DXVK_NVAPI_DRS_NGX_DLSSG_MODE',
    tags: ['FPS'],
    keywords: ['fg', 'mode', 'dynamic', 'auto'],
    optionHints: FG_MODE_HINTS,
  },
  'dlss.fg.dynamicTarget': {
    category: 'frame-gen',
    parentId: 'dlss.fg.override',
    summary: 'Target output frame rate when Frame Generation mode is set to Dynamic.',
    whatItDoes:
      'Tells Dynamic Frame Generation what refresh rate ceiling to aim for. Setting 0 uses the driver default.',
    whenToUse: 'Set slightly below your monitor’s refresh rate (e.g. 138 or 235) when using Dynamic mode.',
    mechanism: 'DXVK_NVAPI_DRS_NGX_DLSSG_DYNAMIC_TARGET_FRAME_RATE',
    tags: ['FPS', 'Advanced'],
    keywords: ['dynamic', 'target', 'fps', 'refresh'],
  },

  // Smooth Motion & Latency / Pacing
  'nv.smoothMotion': {
    category: 'frame-gen',
    summary: 'Driver-level AI frame generation that works in games WITHOUT native DLSS Frame Gen.',
    whatItDoes:
      'Uses the NVIDIA driver to double perceived frame rate (2×) in DirectX/Vulkan games that never added DLSS Frame Generation — great for 60 FPS locked titles or older engines.',
    whenToUse:
      'Enable per-game on titles that lack native DLSS FG (e.g. ELDEN RING or older RPGs). Leave OFF globally unless you want it everywhere.',
    caveat: 'Do NOT combine with DLSS Frame Generation — disable one of the two. Can add slight latency and minor UI artifacts.',
    mechanism: 'NVPRESENT_ENABLE_SMOOTH_MOTION=1',
    tags: ['FPS', 'Universal'],
    keywords: ['smooth motion', 'frame gen', '60fps', 'doubler', 'fluid motion', 'interpolation'],
  },
  'nv.reflex': {
    category: 'performance',
    summary: 'Lowers mouse & controller input latency by keeping the GPU render queue short.',
    whatItDoes:
      'Exposes NVIDIA Reflex support through DXVK-NVAPI’s Vulkan latency layer so supported games synchronize CPU frame submission just-in-time before the GPU renders.',
    whenToUse: 'Recommended ON globally — virtually zero downside and noticeably snappier controls.',
    mechanism: 'DXVK_NVAPI_VKREFLEX=1',
    tags: ['Lower latency', 'Recommended'],
    keywords: ['reflex', 'latency', 'input lag', 'responsive', 'competitive'],
  },
  'perf.fpsLimit': {
    category: 'performance',
    summary: 'Caps maximum game frame rate via DXVK/VKD3D for steadier frame pacing and cooler thermals.',
    whatItDoes:
      'Limits frame submission inside DirectX 9/10/11 (DXVK) and DirectX 12 (VKD3D-Proton). Set to 0 for unlimited.',
    whenToUse:
      'Set 3–5 FPS below your VRR/G-Sync monitor refresh rate (e.g. 141 for 144Hz) to eliminate tearing and keep GPU power/noise down.',
    mechanism: 'DXVK_FRAME_RATE & VKD3D_FRAME_RATE',
    tags: ['Frame pacing', 'Thermals'],
    keywords: ['fps', 'cap', 'limit', 'frame rate', 'gsync', 'vrr', 'tearing', 'stutter'],
  },
  'nv.shaderCacheSize': {
    category: 'performance',
    summary: 'Raises the disk cache cap for compiled NVIDIA shaders to reduce stutter in big libraries.',
    whatItDoes:
      'Increases the maximum size of NVIDIA’s compiled shader cache on disk (in GB). When the cache fills up, older shaders get evicted and must recompile, causing stutter. 0 = driver default.',
    whenToUse: 'Set to 10–20 GB if you rotate between many large modern games.',
    mechanism: '__GL_SHADER_DISK_CACHE_SIZE',
    tags: ['Stutter fix', 'Advanced'],
    keywords: ['shader', 'cache', 'stutter', 'compile', 'disk'],
  },

  // Launch Wrappers
  'wrap.gamemode': {
    category: 'wrappers',
    summary: 'Switches Linux CPU governor to performance mode and raises I/O priority while playing.',
    whatItDoes:
      'Launches the game through Feral Interactive’s gamemoderun daemon, temporarily tuning CPU scaling, scheduling, and power profile until the game exits.',
    whenToUse: 'Recommended ON globally if gamemode is installed.',
    mechanism: 'Prepends `gamemoderun` before game command',
    tags: ['Performance', 'Recommended'],
    keywords: ['gamemode', 'feral', 'cpu', 'governor', 'boost'],
  },
  'wrap.mangohud': {
    category: 'wrappers',
    summary: 'Shows the MangoHud FPS counter, frame-time graph, and hardware stats inside the game.',
    whatItDoes:
      'Wraps the game with MangoHud so you can monitor real-time FPS, 1% lows, frametime spikes, and GPU/CPU metrics directly in-game.',
    whenToUse: 'Toggle on when benchmarking, tuning settings, or checking frametime smoothness.',
    mechanism: 'Prepends `mangohud` before game command',
    tags: ['Monitoring', 'HUD'],
    keywords: ['mangohud', 'fps counter', 'hud', 'overlay', 'frametime', 'benchmark'],
  },
  'wrap.gamescope': {
    category: 'wrappers',
    summary: 'Runs the game inside Valve’s Gamescope micro-compositor.',
    whatItDoes:
      'Isolates the game in a virtual display compositor, useful for forcing resolutions, FSR/NIS upscaling, frame pacing, or tricky HDR/multi-monitor behavior.',
    whenToUse: 'Best enabled per-game when a specific title misbehaves on Wayland or needs custom display scaling.',
    caveat: 'NV Control’s own always-on-top overlay cannot render above a Gamescope session.',
    mechanism: 'Prepends `gamescope <args> --` before game command',
    tags: ['Compositor', 'Advanced'],
    keywords: ['gamescope', 'compositor', 'resolution', 'hdr', 'fullscreen', 'scaling'],
  },
  'wrap.gamescopeArgs': {
    category: 'wrappers',
    parentId: 'wrap.gamescope',
    summary: 'Command-line flags passed to Gamescope (e.g. resolution, refresh rate, fullscreen, HDR).',
    whatItDoes:
      'Shell-quoted flags placed between `gamescope` and `--`. Common flags: `-W 2560 -H 1440 -r 144 -f --hdr-enabled`.',
    whenToUse: 'Customize to match your monitor resolution and refresh rate when Gamescope is enabled.',
    mechanism: 'gamescope <args> -- %command%',
    tags: ['Advanced'],
    keywords: ['gamescope', 'args', 'flags', 'resolution', 'width', 'height'],
  },

  // Proton & Libraries
  'dlss.ngxUpdater': {
    category: 'proton',
    summary: 'Automatically downloads NVIDIA’s newest official DLSS libraries into the Proton prefix.',
    whatItDoes:
      'Enables Proton’s built-in NGX updater so NVIDIA’s driver fetches the latest signed DLSS binaries into the game’s Wine prefix automatically — no manual DLL swapping needed.',
    whenToUse:
      'Recommended ON globally. It is the safest, cleanest way to keep Proton games on the latest DLSS 310.x / 4.5+ binaries.',
    mechanism: 'PROTON_ENABLE_NGX_UPDATER=1',
    tags: ['DLSS Updates', 'Recommended'],
    keywords: ['ngx', 'updater', 'dll', 'auto update', 'dlss version', '310'],
  },
  'dlss.indicator': {
    category: 'proton',
    summary: 'Displays NVIDIA’s debug watermark in-game showing active DLSS version, preset letter, and resolution.',
    whatItDoes:
      'Turns on NVIDIA’s on-screen DLSS HUD indicator in the bottom-left corner so you can verify with 100% certainty that your chosen Preset (e.g. K / L) and DLSS DLL version are active.',
    whenToUse:
      'Turn on briefly to verify your overrides are working, then turn back off for clean gameplay. NV Control automatically clears the registry flag when you turn it back off.',
    mechanism: 'DXVK_NVAPI_SET_NGX_DEBUG_OPTIONS (Proton) / __NGX_SHOW_INDICATOR=1024 (Native)',
    tags: ['Debug', 'Verify'],
    keywords: ['indicator', 'watermark', 'hud', 'verify', 'preset letter', 'debug', 'check'],
  },
  'dlss.streamline': {
    category: 'proton',
    summary: 'Enables driver-side DLSS overrides for games using NVIDIA Streamline SDK.',
    whatItDoes:
      'Sets the Streamline override flag for modern titles that load DLSS/FG through NVIDIA’s Streamline wrapper layer instead of calling NGX directly.',
    whenToUse: 'Leave off unless a Streamline-based game ignores normal DLSS overrides.',
    mechanism: 'DXVK_NVAPI_DRS_SL_DLSS_OVERRIDE=on',
    tags: ['Compatibility', 'Advanced'],
    keywords: ['streamline', 'sl', 'sdk', 'override'],
  },
  'proton.hdr': {
    category: 'proton',
    summary: 'Exposes HDR display output to Windows games running under Proton and DXVK.',
    whatItDoes:
      'Enables HDR plumbing in Proton and DXVK so games detect your HDR-capable Linux desktop (e.g. KDE Plasma Wayland with HDR enabled).',
    whenToUse: 'Enable if you have an HDR monitor with HDR turned on in your Linux display settings.',
    caveat: 'Requires HDR enabled in your Wayland compositor (or Gamescope --hdr-enabled).',
    mechanism: 'PROTON_ENABLE_HDR=1 & DXVK_HDR=1',
    tags: ['Display', 'HDR'],
    keywords: ['hdr', 'color', 'brightness', 'oled', 'wayland'],
  },
  'proton.wayland': {
    category: 'proton',
    summary: 'Runs Proton natively on Wayland instead of going through XWayland.',
    whatItDoes:
      'Switches Wine/Proton to its native Wayland driver, which can reduce input latency, improve HDR support, and fix fractional-scaling blur.',
    whenToUse: 'Test per-game on Wayland desktops — some games love it, while older launchers or anti-cheat titles may still prefer XWayland.',
    caveat: 'Experimental in some Proton builds; turn off for any game with cursor-grab or windowing quirks.',
    mechanism: 'PROTON_ENABLE_WAYLAND=1',
    tags: ['Wayland', 'Advanced'],
    keywords: ['wayland', 'xwayland', 'native', 'scaling', 'latency'],
  },
  'proton.ntsync': {
    category: 'proton',
    summary: 'Uses the Linux kernel’s fast NTSync driver for Windows thread synchronization.',
    whatItDoes:
      'Replaces esync/fsync with the native Linux `/dev/ntsync` kernel primitive, improving CPU efficiency and frame pacing in CPU-heavy Windows games.',
    whenToUse: 'Great to enable on modern Linux kernels (6.14+ / Fedora 45) with Proton 10/11+.',
    mechanism: 'PROTON_USE_NTSYNC=1',
    tags: ['Performance', 'Advanced'],
    keywords: ['ntsync', 'esync', 'fsync', 'kernel', 'cpu', 'sync'],
  },
  'proton.log': {
    category: 'proton',
    summary: 'Writes a detailed Proton diagnostic log file to your home directory on the next launch.',
    whatItDoes:
      'Creates `~/steam-<appid>.log` containing Wine, DXVK, and NVAPI startup output — handy for troubleshooting crashes or verifying env vars.',
    whenToUse: 'Enable only while debugging a broken game, then turn off (logs can grow very large).',
    caveat: 'Writing verbose logs can slightly impact performance and disk space.',
    mechanism: 'PROTON_LOG=1',
    tags: ['Debug', 'Advanced'],
    keywords: ['log', 'debug', 'crash', 'troubleshoot', 'steam'],
  },
  'env.custom': {
    category: 'proton',
    summary: 'Inject arbitrary KEY=VALUE environment variables when the game launches.',
    whatItDoes:
      'Parses shell-quoted `KEY=VALUE` pairs and exports them right before starting the game — useful for specialized DXVK, VKD3D, or Wine tweaks not yet listed above.',
    whenToUse: 'Use for one-off tweaks like `VKD3D_CONFIG=dxr11` or `PROTON_NO_ESYNC=1`.',
    mechanism: 'Exported verbatim by nv-control-run',
    tags: ['Custom', 'Advanced'],
    keywords: ['env', 'environment', 'custom', 'variable', 'vkd3d', 'dxvk'],
  },

  // ── GPU Hardware Controls ─────────────────────────────────────────────────
  'gpu.powerLimit': {
    category: 'power',
    summary: 'Sets the maximum wattage the graphics card is allowed to draw under load.',
    whatItDoes:
      'Lowering power limit reduces heat, fan noise, and electricity use (often with minimal FPS loss). Raising it above stock gives boost clocks extra thermal/power headroom.',
    whenToUse:
      'Try 80–90% of default for whisper-quiet efficiency, or raise toward max if the Monitor shows “Power cap” throttling.',
    caveat: 'Requires administrator approval (pkexec). Hardware safety limits enforced by the VBIOS cannot be exceeded.',
    mechanism: 'NVML nvmlDeviceSetPowerManagementLimit (via nv-control-helper)',
    tags: ['Thermals', 'Performance'],
    risk: 'safe',
    keywords: ['power', 'watt', 'tdp', 'limit', 'quiet', 'heat', 'efficiency', 'undervolt'],
  },
  'gpu.powerMizer': {
    category: 'power',
    summary: 'Controls how aggressively the GPU scales clocks up and down with workload.',
    whatItDoes:
      'Adaptive saves power at idle and boosts under load. Prefer Maximum Performance keeps clocks high while apps run to avoid downclocking stutters in light games.',
    whenToUse:
      'Keep on “Adaptive” for normal desktop use. Try “Prefer maximum performance” if a light game stutters from clocks dropping.',
    caveat: 'Maximum performance increases idle power draw and temperature while 3D apps are open.',
    mechanism: 'NVML PowerMizer / nvidia-settings GpuPowerMizerMode',
    tags: ['Power', 'Frame pacing'],
    risk: 'safe',
    keywords: ['powermizer', 'performance mode', 'adaptive', 'idle', 'clocks', 'stutter'],
  },
  'gpu.persistence': {
    category: 'power',
    summary: 'Keeps the NVIDIA kernel driver loaded even when no graphical apps are open.',
    whatItDoes:
      'Prevents the driver from tearing down GPU state between runs so CUDA/compute jobs start instantly and hardware settings persist on headless systems.',
    whenToUse: 'Usually unnecessary on a desktop session (your compositor already keeps the GPU active). Helpful for headless/compute setups.',
    mechanism: 'NVML Persistence Mode (via nv-control-helper)',
    tags: ['Compute', 'Advanced'],
    risk: 'safe',
    keywords: ['persistence', 'daemon', 'headless', 'cuda'],
  },
  'gpu.clockOffset': {
    category: 'clocks',
    summary: 'Shifts the entire GPU core boost voltage/frequency curve up or down in MHz.',
    whatItDoes:
      'Adds a positive offset (overclocking for extra FPS) or negative offset (downclocking for stability/lower heat) across the GPU’s boost curve.',
    whenToUse:
      'Increase in small +15 to +25 MHz steps while testing in a demanding game. Combine a positive offset with “Lock max GPU clock” for efficient undervolting.',
    caveat: 'Too high an offset will crash games or freeze the display driver. Reset to 0 MHz if unstable.',
    mechanism: 'NVML Graphics Clock Offset (works on Wayland, no Coolbits needed)',
    tags: ['Overclock', 'Caution'],
    risk: 'caution',
    keywords: ['core', 'clock', 'overclock', 'oc', 'mhz', 'undervolt', 'boost'],
  },
  'gpu.memOffset': {
    category: 'clocks',
    summary: 'Raises or lowers VRAM memory clock speed (data-rate MHz).',
    whatItDoes:
      'Increases memory bandwidth for texture- and resolution-heavy workloads (especially 1440p/4K).',
    whenToUse:
      'Step up gradually (+100 to +200 MHz at a time). Note that GDDR6/6X uses error correction — pushing too far can silently reduce FPS before crashing.',
    caveat: 'Excessive memory offsets cause visual artifacts, ECC slowdowns, or crashes.',
    mechanism: 'NVML Memory Clock Offset (works on Wayland)',
    tags: ['Overclock', 'Caution'],
    risk: 'caution',
    keywords: ['memory', 'vram', 'gddr', 'clock', 'overclock', 'bandwidth'],
  },
  'gpu.lockedClocks': {
    category: 'clocks',
    summary: 'Caps the maximum GPU core frequency (0 = unlocked normal boost curve).',
    whatItDoes:
      'Prevents the GPU from boosting past a chosen MHz ceiling. Paired with a positive Core Clock Offset, this achieves a flat undervolt curve: same frequency at lower voltage.',
    whenToUse: 'Advanced undervolting or capping power spikes. Set to 0 to restore normal boost.',
    caveat: 'Setting a very low cap will noticeably reduce game performance.',
    mechanism: 'NVML nvmlDeviceSetGpuLockedClocks (via nv-control-helper)',
    tags: ['Undervolt', 'Advanced'],
    risk: 'moderate',
    keywords: ['lock', 'cap', 'undervolt', 'voltage', 'curve', 'clock'],
  },
  'gpu.memLockedClocks': {
    category: 'clocks',
    summary: 'Pins VRAM to a single hardware frequency state instead of scaling dynamically.',
    whatItDoes: 'Locks the memory clock to one of the GPU’s supported P-state frequencies.',
    whenToUse: 'Leave “Unlocked” for gaming and desktop use. Mainly used for specialized compute benchmarking.',
    mechanism: 'NVML nvmlDeviceSetMemoryLockedClocks',
    tags: ['Advanced'],
    risk: 'moderate',
    keywords: ['memory', 'lock', 'vram', 'pstate'],
  },
  'gpu.fanMode': {
    category: 'cooling',
    summary: 'Choose between the GPU’s automatic thermal fan curve or a manual fixed speed.',
    whatItDoes:
      'Automatic lets the GPU VBIOS ramp fans up and down safely with temperature (including 0 RPM idle stop). Manual locks fans to the percentage you choose below.',
    whenToUse:
      'Keep on “Automatic” for daily use. Switch to “Manual” only if you want extra airflow during heavy tuning or testing.',
    caveat: 'In Manual mode the GPU will NOT automatically ramp fans up if it gets hot — keep an eye on temperatures!',
    mechanism: 'NVML Fan Control Policy (via nv-control-helper)',
    tags: ['Thermals', 'Caution'],
    risk: 'moderate',
    keywords: ['fan', 'cooling', 'noise', 'rpm', 'auto', 'manual', 'thermal'],
  },
  'gpu.fanSpeed': {
    category: 'cooling',
    parentId: 'gpu.fanMode',
    summary: 'Fixed target fan speed applied across all controllable fans on this GPU.',
    whatItDoes: 'Locks all GPU fans to a constant percentage when Fan Control is set to Manual.',
    whenToUse: 'Set 60–80% while stress-testing an overclock, then return Fan Control to Automatic afterward.',
    caveat: 'Setting a low manual speed under heavy load can cause thermal throttling.',
    mechanism: 'NVML nvmlDeviceSetFanSpeed_v2 (via nv-control-helper)',
    tags: ['Thermals', 'Caution'],
    risk: 'caution',
    keywords: ['fan', 'speed', 'percent', 'cooling', 'rpm'],
  },
  'gpu.digitalVibrance': {
    category: 'display',
    summary: 'Boosts or reduces display color saturation directly in the NVIDIA display pipeline.',
    whatItDoes: 'Applies a driver-level saturation curve (similar to Digital Vibrance on Windows).',
    whenToUse: 'Popular in competitive shooters for making colors pop. Requires an X11 session.',
    caveat: 'Not supported by NVIDIA’s Wayland driver (nvidia-settings is X11-only).',
    mechanism: 'nvidia-settings DigitalVibrance (X11 only)',
    tags: ['X11 only', 'Color'],
    risk: 'safe',
    keywords: ['vibrance', 'saturation', 'color', 'display', 'x11', 'wayland'],
  },
  'gpu.imageSharpening': {
    category: 'display',
    summary: 'Applies a lightweight driver-level sharpening filter across the display output.',
    whatItDoes: 'Sharpens soft textures and upscaled images via nvidia-settings on X11.',
    whenToUse: 'Optional clarity boost on X11 sessions.',
    caveat: 'Not supported on Wayland sessions (requires nvidia-settings on X11).',
    mechanism: 'nvidia-settings ImageSharpening (X11 only)',
    tags: ['X11 only', 'Visual quality'],
    risk: 'safe',
    keywords: ['sharpening', 'clarity', 'nis', 'display', 'x11', 'wayland'],
  },
}

// ── DLSS Preset Quick Reference (for the inline cheat sheet) ────────────────

export interface PresetReferenceRow {
  badge: string
  family: 'Transformer' | 'CNN'
  title: string
  summary: string
}

export const DLSS_PRESET_REFERENCE: PresetReferenceRow[] = [
  {
    badge: 'Latest',
    family: 'Transformer',
    title: 'Latest / Recommended (DLSS 4.5+)',
    summary: 'Best default for almost every title. Automatically picks NVIDIA’s newest Transformer model.',
  },
  {
    badge: 'K',
    family: 'Transformer',
    title: 'Preset K (2nd-Gen Transformer)',
    summary: 'Extremely stable edges, crisp fine details, and much less ghosting than older CNN models.',
  },
  {
    badge: 'L / M',
    family: 'Transformer',
    title: 'Presets L & M (Motion / Sharpness)',
    summary: 'Transformer variants tuned for sharper detail (L) and cleaner fast camera motion (M).',
  },
  {
    badge: 'E / C',
    family: 'CNN',
    title: 'Presets E & C (Classic CNN)',
    summary: 'Lower GPU compute cost on older RTX cards. E balances stability; C favors fast motion.',
  },
]

// ── DLSS Quality Mode Render Scale Ratios ───────────────────────────────────

export const DLSS_SCALE_PCT: Record<string, { pct: number; note: string }> = {
  dlaa: { pct: 100, note: '100% native + AI AA' },
  quality: { pct: 67, note: '67% internal scale' },
  balanced: { pct: 58, note: '58% internal scale' },
  performance: { pct: 50, note: '50% internal scale' },
  ultra_performance: { pct: 33, note: '33% internal scale' },
}

// ── Future-Proof Helpers ────────────────────────────────────────────────────

/** Infer category id for ANY control — known or newly added by a future backend! */
export function resolveCategoryId(
  control: Control,
  domain: 'profile' | 'gpu' | 'game-settings',
): string {
  const known = CONTROL_GUIDES[control.id]
  if (known) return known.category

  if (domain === 'profile') {
    const g = control.group.toLowerCase()
    if (g.includes('super') || g.includes('ray')) return 'dlss-upscaling'
    if (g.includes('frame')) return 'frame-gen'
    if (g.includes('latency') || g.includes('pacing') || g.includes('perf')) return 'performance'
    if (g.includes('wrap')) return 'wrappers'
    if (g.includes('proton') || g.includes('lib') || g.includes('env')) return 'proton'
  } else if (domain === 'gpu') {
    const g = control.group.toLowerCase()
    if (g.includes('power')) return 'power'
    if (g.includes('clock')) return 'clocks'
    if (g.includes('cool') || g.includes('fan')) return 'cooling'
    if (g.includes('display')) return 'display'
  }

  return `group:${control.group.toLowerCase().replace(/[^a-z0-9]+/g, '-')}`
}

export function getCategoryMeta(
  catId: string,
  domain: 'profile' | 'gpu' | 'game-settings',
  fallbackGroupName?: string,
): CategoryMeta {
  if (domain === 'profile' && PROFILE_CATEGORIES[catId]) return PROFILE_CATEGORIES[catId]
  if (domain === 'gpu' && GPU_CATEGORIES[catId]) return GPU_CATEGORIES[catId]

  const label = fallbackGroupName ?? catId.replace(/^group:/, '').replace(/-/g, ' ')
  return {
    id: catId,
    label: label.charAt(0).toUpperCase() + label.slice(1),
    description: `Configure ${label.toLowerCase()} settings.`,
    icon: domain === 'game-settings' ? 'sliders' : 'wrench',
    order: 50,
  }
}

/**
 * Resolve the true effective value of a control, fixing the real-backend case
 * where per-game inherited controls have `value === null`.
 */
export function resolveEffectiveValue(
  control: Control,
  inheritedValues?: Record<string, Json>,
  pendingValues?: Record<string, Json>,
): Json {
  if (pendingValues && control.id in pendingValues) {
    return pendingValues[control.id]
  }
  if (control.value !== null && control.value !== undefined) {
    return control.value
  }
  if (inheritedValues && control.id in inheritedValues && inheritedValues[control.id] !== null) {
    return inheritedValues[control.id]
  }
  return control.default
}

/** Enrich select options with human descriptions from the catalog while preserving any backend descriptions. */
export function enrichSelectOptions(control: Control): SelectOption[] {
  if (control.kind.type !== 'select') return []
  const hints = CONTROL_GUIDES[control.id]?.optionHints
  return control.kind.options.map((opt) => {
    if (opt.description) return opt
    const key = typeof opt.value === 'string' || typeof opt.value === 'number' ? String(opt.value) : JSON.stringify(opt.value)
    const hint = hints?.[key]
    return hint ? { ...opt, description: hint } : opt
  })
}

/** Human-readable value formatter for badges, summaries, and diffs. */
export function formatControlValue(control: Control, value: Json): string {
  if (value === null || value === undefined) return 'Default'
  if (control.kind.type === 'toggle') {
    return value ? 'On' : 'Off'
  }
  if (control.kind.type === 'slider') {
    const n = Number(value)
    if (n === 0 && (control.id === 'perf.fpsLimit' || control.id === 'gpu.lockedClocks' || control.id === 'nv.shaderCacheSize' || control.id === 'dlss.fg.dynamicTarget')) {
      return control.id === 'perf.fpsLimit' ? 'Unlimited' : control.id === 'gpu.lockedClocks' ? 'Unlocked' : 'Auto'
    }
    const unit = control.kind.unit
    if (!unit) return String(n)
    return unit === '%' ? `${n}%` : `${n} ${unit}`
  }
  if (control.kind.type === 'select') {
    const found = control.kind.options.find((o) => JSON.stringify(o.value) === JSON.stringify(value))
    return found ? found.label : String(value)
  }
  const s = String(value).trim()
  return s.length > 0 ? s : 'Empty'
}

/** True if the effective value differs from the factory/driver default. */
export function isControlModified(control: Control, effectiveVal: Json): boolean {
  return JSON.stringify(effectiveVal) !== JSON.stringify(control.default)
}

/** Short summary description for a control, falling back cleanly to backend description. */
export function getControlSummary(control: Control): string {
  return CONTROL_GUIDES[control.id]?.summary ?? control.description ?? ''
}

/** Check if a control matches a user search query across label, summary, guide, keywords, and env var. */
export function matchesControlQuery(control: Control, query: string): boolean {
  const q = query.trim().toLowerCase()
  if (!q) return true
  const guide = CONTROL_GUIDES[control.id]
  const haystack = [
    control.id,
    control.label,
    control.group,
    control.description ?? '',
    guide?.summary ?? '',
    guide?.whatItDoes ?? '',
    guide?.whenToUse ?? '',
    guide?.mechanism ?? '',
    ...(guide?.tags ?? []),
    ...(guide?.keywords ?? []),
  ]
    .join(' ')
    .toLowerCase()
  return q.split(/\s+/).every((part) => haystack.includes(part))
}
