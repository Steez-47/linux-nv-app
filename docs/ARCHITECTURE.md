# NV Control — Architecture & Work Split

A modern NVIDIA control panel for Linux. **Tauri v2** (Rust backend, WebKitGTK
webview) with a **Svelte 5 + TypeScript** UI styled as "liquid glass".

Target dev machine: Fedora 45, KDE Plasma **Wayland**, NVIDIA 615.78 proprietary
driver, RTX 4070 SUPER, Steam with Proton 11 / Experimental.

## Repo layout

```
rust-toolchain.toml          pinned Rust 1.96.0 (do NOT run `rustup default`)
src-tauri/
  Cargo.toml                 all deps pre-declared (ask integrator before adding big ones)
  tauri.conf.json            windows: "main" (index.html) + "overlay" (overlay.html, hidden)
  src/
    lib.rs                   builder + command registration       [integrator]
    models.rs                SHARED CONTRACT (mirrored in ui/src/lib/types.ts) [integrator]
    error.rs  paths.rs  settings.rs                                [integrator]
    gpu/                     NVML telemetry + controls             [Claude-2 Opus]
    overlay/                 overlay window, hotkey, tray, system_info [Claude-2 Opus]
    bin/nv-control-helper.rs pkexec helper                         [Claude-2 Opus]
    games/                   discovery, DLSS libs, profiles, launcher, active game [GPT 6.2 Sol]
    bin/nv-control-run.rs    Steam launch wrapper                  [GPT 6.2 Sol]
    gamesettings/            config files + curated game settings  [Claude-2 Sonnet]
ui/
  index.html  src/main.ts  src/App.svelte  src/pages/  src/components/   [Gemini Neon]
  overlay.html  src/overlay/                                              [Gemini Hydrogen]
  src/lib/types.ts  src/lib/api.ts                                        [integrator]
  src/lib/mock.ts            browser mock backend (UI owners may extend)
  src/lib/styles/tokens.css  shared glass tokens (Neon may tune values, keep names)
```

**Rule: only edit files you own.** Need a contract change (new command, new field)?
Make the minimal additive change to `models.rs` + `types.ts` + `api.ts` and call it
out in your final report — the integrator reconciles.

## Commands

All commands are declared (as stubs) in each module's `mod.rs` and registered in
`lib.rs`. Signatures are fixed; implement the bodies. Splitting a module into
sub-files (`gpu/nvml.rs`, …) is encouraged — keep the `#[tauri::command]` fns
re-exported from `mod.rs` under the same names.

Errors: return `AppError` (`error.rs`). The UI shows `message` to the user, so
make messages actionable ("Close Steam before installing the launcher").

## Key technical facts (researched 2026-11)

### DLSS overrides on Linux
Source: NVIDIA driver guide "DLSS / Smooth Motion / Reflex" (615) and DXVK-NVAPI wiki
"Passing driver settings".

* **Proton games:** DXVK-NVAPI reads driver-settings (DRS) from env vars:
  `DXVK_NVAPI_DRS_<KEY>=<VALUE>` (one per key; preferred) or
  `DXVK_NVAPI_DRS_SETTINGS=key=value,key=value`. Values are case-insensitive.
  These are read **at game launch** ⇒ every DLSS override is `ApplyTiming::NextLaunch`.
* **Native Linux games:** no preset override support. Only DLL replacement of
  `libnvidia-ngx-dlss.so.<ver>` in the game dir, and `__NGX_SHOW_INDICATOR=1024`.
* **DLL updates (Proton):** `PROTON_ENABLE_NGX_UPDATER=1` makes the driver download
  the newest DLSS into `<steamapps>/compatdata/<appid>/pfx/drive_c/ProgramData/NVIDIA/NGX/models/`
  (`nvngx_config.txt` has `[dlss] app_<HEX> = 310.5.2` style entries).
  Manual swap: replace `nvngx_dlss.dll` (SR), `nvngx_dlssg.dll` (FG),
  `nvngx_dlssd.dll` (RR) in the game dir. Official binaries:
  `https://github.com/NVIDIA/DLSS` → `lib/Windows_x86_64/rel/` and
  `lib/Linux_x86_64/rel/` (use GitHub API tags/commits for version list).

### Profile control ids → environment (games module)

`null` in a game profile = inherit global. Only emit env for non-default values.

| Control id | Kind | Env produced |
|---|---|---|
| `dlss.sr.override` | toggle | `DXVK_NVAPI_DRS_NGX_DLSS_SR_OVERRIDE=on` |
| `dlss.sr.preset` | select: `default`, `render_preset_latest`, `render_preset_a`…`render_preset_o` | `DXVK_NVAPI_DRS_NGX_DLSS_SR_OVERRIDE_RENDER_PRESET_SELECTION=<v>` |
| `dlss.sr.mode` | select: `default`,`dlaa`,`quality`,`balanced`,`performance`,`ultra_performance`,`custom` | `DXVK_NVAPI_DRS_NGX_DLSS_SR_MODE=<v>`; `dlaa` also `DXVK_NVAPI_DRS_NGX_DLAA_OVERRIDE=dlaa_on` |
| `dlss.sr.scale` | slider 33–100 % (only when mode=custom) | `DXVK_NVAPI_DRS_NGX_DLSS_SR_OVERRIDE_SCALING_RATIO=<n>` |
| `dlss.rr.override` / `dlss.rr.preset` / `dlss.rr.mode` | as SR | `…_NGX_DLSS_RR_OVERRIDE`, `…_NGX_DLSS_RR_OVERRIDE_RENDER_PRESET_SELECTION`, `…_NGX_DLSS_RR_MODE` |
| `dlss.fg.override` | toggle | `DXVK_NVAPI_DRS_NGX_DLSS_FG_OVERRIDE=on` |
| `dlss.fg.preset` | select (`default`, `render_preset_latest`, a…) | `…_NGX_DLSS_FG_OVERRIDE_RENDER_PRESET_SELECTION` |
| `dlss.fg.multiFrame` | select 0–5 (0 app, 1=2×, 2=3×, 3=4×, 4=5×, 5=6×; ≥2 needs RTX 50) | `DXVK_NVAPI_DRS_NGX_DLSSG_MULTI_FRAME_COUNT=<n>` |
| `dlss.fg.mode` | select `default`,`on`,`off`,`auto`,`dynamic` | `DXVK_NVAPI_DRS_NGX_DLSSG_MODE` |
| `dlss.fg.dynamicTarget` | slider fps (advanced) | `DXVK_NVAPI_DRS_NGX_DLSSG_DYNAMIC_TARGET_FRAME_RATE` |
| `dlss.streamline` | toggle (advanced) | `DXVK_NVAPI_DRS_SL_DLSS_OVERRIDE=on` |
| `dlss.ngxUpdater` | toggle | `PROTON_ENABLE_NGX_UPDATER=1` |
| `dlss.indicator` | toggle | Proton: `DXVK_NVAPI_SET_NGX_DEBUG_OPTIONS=DLSSIndicator=1024,DLSSGIndicator=2` (when turned OFF after being on, emit `…=DLSSIndicator=0,DLSSGIndicator=0` — it persists in the prefix registry); Native: `__NGX_SHOW_INDICATOR=1024` |
| `nv.smoothMotion` | toggle | `NVPRESENT_ENABLE_SMOOTH_MOTION=1` (warn: don't combine with DLSS FG) |
| `nv.reflex` | toggle | `DXVK_NVAPI_VKREFLEX=1` |
| `nv.shaderCacheSize` | slider GB (advanced) | `__GL_SHADER_DISK_CACHE_SIZE=<bytes>` |
| `perf.fpsLimit` | slider 0–360 | `DXVK_FRAME_RATE=<n>` and `VKD3D_FRAME_RATE=<n>` (0 ⇒ none) |
| `wrap.gamemode` | toggle | prepend `gamemoderun` (only if installed) |
| `wrap.mangohud` | toggle | prepend `mangohud` (or `MANGOHUD=1`) |
| `wrap.gamescope` | toggle (advanced) + `wrap.gamescopeArgs` text | prepend `gamescope <args> --` |
| `proton.hdr` | toggle | `PROTON_ENABLE_HDR=1`, `DXVK_HDR=1` |
| `proton.wayland` | toggle (advanced) | `PROTON_ENABLE_WAYLAND=1` |
| `proton.ntsync` | toggle (advanced) | `PROTON_USE_NTSYNC=1` |
| `proton.log` | toggle (advanced) | `PROTON_LOG=1` |
| `env.custom` | text `KEY=VAL KEY2=VAL2` (advanced) | parsed & exported verbatim |

Controls that do not apply to a game (e.g. DRS keys on a native game) must be
`available: false` with a reason. The browser mock (`ui/src/lib/mock.ts`) shows
the expected shape.

**Launcher flow:** user sets Steam launch options to `nv-control-run %command%`
once (or `launcher_install` writes it into
`~/.local/share/Steam/userdata/<uid>/config/localconfig.vdf` → `UserLocalConfigStore/Software/Valve/Steam/apps/<appid>/LaunchOptions` — **only while Steam is not running**, with a backup).
`nv-control-run` reads `SteamAppId`/`SteamGameId` env, merges global + game profile
from `~/.config/nv-control/profiles/{global,steam_<appid>}.toml`, exports env,
prepends wrappers, and `exec`s. It must never fail to launch the game: on any
error, log to `~/.cache/nv-control/run.log` and exec the original command unchanged.
Install a copy/symlink to `~/.local/bin/nv-control-run` on first run.

### GPU controls (gpu module)

| Control id | Backend | Notes |
|---|---|---|
| `gpu.powerLimit` | NVML `set_power_management_limit` (root → helper) | W, min/max from NVML constraints |
| `gpu.clockOffset` / `gpu.memOffset` | NVML clock offset APIs (root → helper) | Works on Wayland (no Coolbits needed with NVML) |
| `gpu.lockedClocks` | NVML `set_gpu_locked_clocks` / reset (root) | advanced |
| `gpu.persistence` | NVML persistence mode (root) | advanced |
| `gpu.powerMizer` | `nvidia-settings -a [gpu:0]/GpuPowerMizerMode=` | X11 only ⇒ unavailable on Wayland w/ reason |
| `gpu.fanMode` / `gpu.fanSpeed` | NVML fan control (`set_fan_speed`, `set_default_fan_speed`) (root) | per-fan; fall back to nvidia-settings on X11 |
| `gpu.digitalVibrance` | `nvidia-settings -a DigitalVibrance=` | X11 only |
| `gpu.imageSharpening` | nvidia-settings (if supported) | X11 only |

Root operations go through `pkexec <abs path>/nv-control-helper <op> <gpu> <value>`
with strict argument validation in the helper. Saved values live in
`<data>/gpu-state.json` for `apply_gpu_on_start`.

### Overlay (overlay module)

* Hidden `overlay` window (transparent, undecorated, always-on-top, skip-taskbar).
* Hotkey, in order of preference:
  1. **XDG GlobalShortcuts portal** via `ashpd` (works on KDE/GNOME Wayland; user approves once).
  2. **X11** `tauri-plugin-global-shortcut` when `XDG_SESSION_TYPE=x11`.
  3. **External**: user binds `nv-control --toggle-overlay` in DE shortcuts
     (single-instance plugin forwards argv → `overlay::handle_cli`).
* Overlay shows: active game, live telemetry, the game's DLSS profile controls
  (marked "applies next launch"), quick GPU controls (power limit), in-game
  settings for known games.
* Wayland caveat: an always-on-top window shows over *borderless/windowed*
  games; exclusive fullscreen on XWayland may cover it. Gamescope sessions will not
  show it. Document this in UI (`OverlayStatus.warning`).

### In-game settings (gamesettings module)

* Discover config files: game install dir, Proton prefix
  `pfx/drive_c/users/steamuser/{Documents,My Documents,AppData/Local,AppData/LocalLow,AppData/Roaming,Saved Games}`,
  native `~/.config/<game>`, `~/.local/share/<game>`, Unity `~/.config/unity3d/<company>/<game>/prefs`.
* Generic parse/write for INI, XML, JSON, CFG, VDF — preserve comments/order where
  feasible; **always** back up as `<file>.nvctl-bak` before first write.
* Curated descriptors (`src-tauri/src/gamesettings/known/*.json`, `include_str!`'d)
  map friendly `Control`s to file+key, plus presets.

## Build & run

```bash
cd ui && npm install && npm run dev            # UI only, mock backend, http://localhost:5173
cargo build --manifest-path src-tauri/Cargo.toml   # backend
cargo test  --manifest-path src-tauri/Cargo.toml
cd ui && npx tauri dev                          # full app
```
