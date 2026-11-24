<script lang="ts">
  import {
    Activity,
    AlertTriangle,
    Check,
    Copy,
    Eye,
    EyeOff,
    Gamepad2,
    Gauge,
    Keyboard,
    SlidersHorizontal,
    Sparkles,
    Terminal,
  } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import GlassSegmented from '../components/GlassSegmented.svelte'
  import GlassSlider from '../components/GlassSlider.svelte'
  import GlassToggle from '../components/GlassToggle.svelte'
  import { api, errorMessage } from '../lib/api'
  import { app } from '../lib/stores/app.svelte'
  import { telemetry } from '../lib/stores/telemetry.svelte'
  import { toasts } from '../lib/stores/toasts.svelte'
  import type { HotkeyBackend, OverlayPosition } from '../lib/types'

  const POSITIONS: { value: OverlayPosition; label: string }[] = [
    { value: 'left', label: 'Left' },
    { value: 'center', label: 'Center' },
    { value: 'right', label: 'Right' },
  ]

  let recording = $state(false)
  let toggling = $state(false)
  let copiedCmd = $state(false)

  const latest = $derived(telemetry.latest(app.selectedGpuIndex))

  onMount(async () => {
    try {
      app.overlayStatus = await api.overlayStatus()
    } catch {
      // ignore
    }
  })

  function backendSummary(b: HotkeyBackend | undefined): { title: string; detail: string } {
    if (b === 'portal') {
      return {
        title: 'XDG GlobalShortcuts Portal',
        detail: 'Native Wayland global hotkey (KDE Plasma, GNOME, Hyprland). Your desktop asks once to approve the shortcut.',
      }
    }
    if (b === 'x11') {
      return {
        title: 'X11 Global Shortcut',
        detail: 'Direct X11 global key grab managed by NV Control.',
      }
    }
    return {
      title: 'External Desktop Shortcut',
      detail: 'Bind the fallback toggle command below inside your desktop environment’s keyboard shortcuts.',
    }
  }

  const backendInfo = $derived(backendSummary(app.overlayStatus?.backend))

  async function toggleOverlayPreview() {
    toggling = true
    try {
      const next = await api.overlayToggle()
      app.overlayStatus = next
      toasts.info(next.visible ? 'Overlay preview shown' : 'Overlay hidden')
    } catch (e) {
      toasts.error(errorMessage(e))
    } finally {
      toggling = false
    }
  }

  function handleRecorderKeyDown(e: KeyboardEvent) {
    if (!recording) return
    e.preventDefault()
    e.stopPropagation()

    if (e.key === 'Escape') {
      recording = false
      return
    }

    const ignored = new Set(['Control', 'Shift', 'Alt', 'Meta', 'Super', 'OS'])
    if (ignored.has(e.key)) return

    const parts: string[] = []
    if (e.ctrlKey) parts.push('Ctrl')
    if (e.altKey) parts.push('Alt')
    if (e.shiftKey) parts.push('Shift')
    if (e.metaKey) parts.push('Super')

    let keyName = e.key
    if (keyName === ' ') keyName = 'Space'
    else if (keyName.length === 1) keyName = keyName.toUpperCase()
    parts.push(keyName)

    const combo = parts.join('+')
    recording = false
    app.updateSettings({ overlayHotkey: combo })
  }

  async function copyCommand() {
    const cmd = app.overlayStatus?.toggleCommand ?? 'nv-control --toggle-overlay'
    try {
      await navigator.clipboard.writeText(cmd)
      copiedCmd = true
      toasts.success('Copied toggle command')
      setTimeout(() => (copiedCmd = false), 1800)
    } catch {
      toasts.error('Clipboard unavailable')
    }
  }
</script>

<svelte:window onkeydown={handleRecorderKeyDown} />

<div class="overlay-page page-enter">
  <div class="page-header">
    <div>
      <h1 class="page-title">In-Game Overlay</h1>
      <p class="page-subtitle">
        Always-on-top glass HUD toggled with <kbd>{app.settings.overlayHotkey}</kbd> for live telemetry, per-game DLSS overrides, and quick GPU power limits.
      </p>
    </div>

    <button type="button" class="btn btn--filled btn--sm pressable" disabled={toggling} onclick={toggleOverlayPreview}>
      {#if app.overlayStatus?.visible}
        <EyeOff size={15} />
        <span>Hide overlay</span>
      {:else}
        <Eye size={15} />
        <span>Preview live overlay</span>
      {/if}
    </button>
  </div>

  <div class="ov-grid">
    <!-- Left: Interactive Screen Placement & Content Preview -->
    <div class="ov-col">
      <section class="glass preview-card">
        <div class="pc-head">
          <div>
            <h3>Live placement preview</h3>
            <span class="caption">
              Anchored <strong>{app.settings.overlayPosition}</strong> · {Math.round(app.settings.overlayOpacity * 100)}% opacity
            </span>
          </div>
          {#if app.overlayStatus?.visible}
            <span class="badge tone-ok"><span class="dot live"></span>Visible</span>
          {:else}
            <span class="badge">Hidden</span>
          {/if}
        </div>

        <!-- Simulated Display Stage -->
        <div class="screen-stage" data-pos={app.settings.overlayPosition}>
          <div class="screen-scene" aria-hidden="true">
            <span class="scene-fps mono">144 FPS · DX12</span>
            <span class="scene-cross">+</span>
            <div class="scene-hud">
              <span></span>
            </div>
          </div>

          <div
            class="mini-hud"
            style="opacity: {Math.max(0.45, app.settings.overlayOpacity)}"
          >
            <div class="mh-head">
              <span class="mh-brand">NV</span>
              <span class="mh-game">{app.overlayStatus?.activeGame?.name ?? 'Global Profile'}</span>
            </div>

            {#if app.settings.overlayShowTelemetry}
              <div class="mh-telem mono">
                <span>{app.formatTemp(latest?.temperatureC)}</span>
                <span>{latest?.gpuUtilPct ?? 0}%</span>
                <span>{latest?.powerDrawW != null ? `${Math.round(latest.powerDrawW)}W` : '—'}</span>
              </div>
            {/if}

            <div class="mh-tabs">
              <span class="is-on">DLSS</span>
              <span>Game</span>
              <span>GPU</span>
              <span>Info</span>
            </div>

            <div class="mh-rows">
              <div class="mh-row"><span>Super Resolution</span><span class="mh-pill"></span></div>
              <div class="mh-row"><span>Preset: Latest</span><span class="mh-val"></span></div>
              <div class="mh-row"><span>NVIDIA Reflex</span><span class="mh-pill"></span></div>
            </div>
          </div>
        </div>

        <div class="inside-grid">
          <div class="inside-item">
            <Activity size={14} />
            <div>
              <strong>Live Vitals</strong>
              <span>Temp, GPU %, power & sparkline</span>
            </div>
          </div>
          <div class="inside-item">
            <Sparkles size={14} />
            <div>
              <strong>DLSS Overrides</strong>
              <span>Switch presets (applies next launch)</span>
            </div>
          </div>
          <div class="inside-item">
            <SlidersHorizontal size={14} />
            <div>
              <strong>In-Game Config</strong>
              <span>Quick curated graphics presets</span>
            </div>
          </div>
          <div class="inside-item">
            <Gauge size={14} />
            <div>
              <strong>GPU Quick Tune</strong>
              <span>Adjust power limit live in-game</span>
            </div>
          </div>
        </div>
      </section>

      {#if app.overlayStatus?.warning}
        <div class="banner tone-warn">
          <AlertTriangle size={18} />
          <div>
            <strong>Wayland & fullscreen note</strong>
            <p>{app.overlayStatus.warning}</p>
          </div>
        </div>
      {/if}
    </div>

    <!-- Right: Structured Configuration Cards -->
    <div class="ov-col">
      <!-- Shortcut & Target Card -->
      <section class="glass cfg-card">
        <header class="cc-head">
          <Keyboard size={15} />
          <h3>Shortcut & status</h3>
        </header>

        <div class="cfg-rows">
          <div class="cfg-row">
            <div class="cfg-meta">
              <strong>Toggle hotkey</strong>
              <p class="caption">Click the key badge, then press your preferred shortcut. Press Esc to cancel.</p>
            </div>
            <button type="button" class="key-btn pressable" onclick={() => (recording = !recording)}>
              <kbd class:listening={recording}>
                {recording ? 'Press keys…' : app.settings.overlayHotkey}
              </kbd>
            </button>
          </div>

          <div class="cfg-row">
            <div class="cfg-meta">
              <strong>{backendInfo.title}</strong>
              <p class="caption">{backendInfo.detail}</p>
            </div>
            <span class="badge tone-info mono">{app.overlayStatus?.backend ?? 'portal'}</span>
          </div>

          <div class="cfg-row">
            <div class="cfg-meta">
              <strong>Detected target game</strong>
              <p class="caption">The overlay automatically focuses whichever game is currently running.</p>
            </div>
            <span class="target-val">
              <Gamepad2 size={13} />
              <span>{app.overlayStatus?.activeGame?.name ?? 'None detected'}</span>
            </span>
          </div>
        </div>
      </section>

      <!-- Layout & Opacity Card -->
      <section class="glass cfg-card">
        <header class="cc-head">
          <SlidersHorizontal size={15} />
          <h3>Layout & appearance</h3>
        </header>

        <div class="cfg-rows">
          <div class="cfg-row">
            <div class="cfg-meta">
              <strong>Screen position</strong>
              <p class="caption">Where the overlay slides in on your monitor.</p>
            </div>
            <GlassSegmented
              options={POSITIONS}
              value={app.settings.overlayPosition}
              size="sm"
              ariaLabel="Overlay position"
              onchange={(v) => app.updateSettings({ overlayPosition: v })}
            />
          </div>

          <div class="cfg-row">
            <div class="cfg-meta">
              <strong>Surface opacity</strong>
              <p class="caption">Higher opacity improves legibility over bright game scenes.</p>
            </div>
            <GlassSlider
              value={Math.round(app.settings.overlayOpacity * 100)}
              min={40}
              max={100}
              step={1}
              unit="%"
              ariaLabel="Overlay opacity"
              onchange={(v) => app.updateSettings({ overlayOpacity: Math.round(v) / 100 })}
            />
          </div>

          <div class="cfg-row">
            <div class="cfg-meta">
              <strong>Live telemetry strip</strong>
              <p class="caption">Show temperature, load, power draw, and clocks at the top of the HUD.</p>
            </div>
            <GlassToggle
              checked={app.settings.overlayShowTelemetry}
              ariaLabel="Show live telemetry in overlay"
              onchange={(v) => app.updateSettings({ overlayShowTelemetry: v })}
            />
          </div>
        </div>
      </section>

      <!-- External Desktop Shortcut Fallback -->
      <section class="glass cfg-card">
        <header class="cc-head">
          <Terminal size={15} />
          <h3>Desktop shortcut fallback</h3>
        </header>
        <p class="caption cc-desc">
          If your compositor blocks global shortcuts, bind this CLI command in KDE Plasma System Settings → Shortcuts or GNOME Keyboard Shortcuts.
        </p>
        <div class="copy-row">
          <code class="mono selectable">{app.overlayStatus?.toggleCommand ?? 'nv-control --toggle-overlay'}</code>
          <button type="button" class="btn btn--glass btn--sm pressable" onclick={copyCommand}>
            {#if copiedCmd}
              <Check size={13} />
              <span>Copied</span>
            {:else}
              <Copy size={13} />
              <span>Copy</span>
            {/if}
          </button>
        </div>
      </section>
    </div>
  </div>
</div>

<style>
  .overlay-page {
    display: grid;
    gap: var(--s-4);
  }

  .ov-grid {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.15fr);
    gap: var(--s-4);
    align-items: start;
  }

  .ov-col {
    display: grid;
    gap: var(--s-4);
  }

  .preview-card,
  .cfg-card {
    padding: var(--s-5);
    border-radius: var(--r-xl);
    display: grid;
    gap: var(--s-4);
  }

  .pc-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--s-3);
  }

  .pc-head h3,
  .cc-head h3 {
    font-family: var(--font-body);
    font-size: var(--t-headline);
    font-weight: 650;
    letter-spacing: 0;
    text-transform: none;
    color: var(--text-1);
  }

  .cc-head {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--accent-text);
  }

  .cc-desc {
    margin-top: -6px;
  }

  /* Interactive Display Preview */
  .screen-stage {
    position: relative;
    aspect-ratio: 16 / 10;
    border-radius: var(--r-lg);
    overflow: hidden;
    padding: 12px;
    display: flex;
    align-items: stretch;
    justify-content: flex-end;
    background:
      radial-gradient(circle at 25% 25%, var(--wp-1), transparent 55%),
      radial-gradient(circle at 80% 75%, var(--wp-2), transparent 55%),
      linear-gradient(155deg, color-mix(in oklab, var(--bg) 82%, var(--wp-3)), var(--bg));
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
  }

  .screen-stage[data-pos='left'] {
    justify-content: flex-start;
  }

  .screen-stage[data-pos='center'] {
    justify-content: center;
    align-items: center;
  }

  .screen-stage[data-pos='right'] {
    justify-content: flex-end;
  }

  .screen-scene {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }

  .scene-fps {
    position: absolute;
    top: 10px;
    left: 12px;
    font-size: 10px;
    color: var(--text-3);
  }

  .scene-cross {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    font-size: 18px;
    color: var(--text-3);
    opacity: 0.35;
  }

  .scene-hud {
    position: absolute;
    bottom: 12px;
    left: 12px;
    width: 72px;
    height: 5px;
    border-radius: 99px;
    background: var(--fill-2);
    overflow: hidden;
  }

  .scene-hud span {
    display: block;
    width: 68%;
    height: 100%;
    background: var(--success);
  }

  .mini-hud {
    position: relative;
    z-index: 1;
    width: 44%;
    min-width: 146px;
    max-height: 100%;
    border-radius: var(--r-md);
    padding: 9px;
    background: var(--glass-thick);
    box-shadow: var(--shadow-3), inset 0 0 0 var(--stroke-w) var(--glass-rim);
    display: grid;
    gap: 7px;
    align-content: start;
    transition: opacity var(--dur-1) var(--ease-out);
  }

  .screen-stage[data-pos='center'] .mini-hud {
    height: 86%;
  }

  .mh-head {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .mh-brand {
    font-size: 9px;
    font-weight: 700;
    padding: 2px 5px;
    border-radius: 4px;
    background: var(--accent);
    color: var(--accent-ink);
  }

  .mh-game {
    font-size: 10px;
    font-weight: 600;
    color: var(--text-1);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .mh-telem {
    display: flex;
    justify-content: space-between;
    padding: 4px 6px;
    border-radius: var(--r-xs);
    background: var(--fill);
    font-size: 9.5px;
    color: var(--text-2);
  }

  .mh-tabs {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 3px;
    font-size: 8.5px;
    text-align: center;
    color: var(--text-3);
  }

  .mh-tabs span {
    padding: 3px 0;
    border-radius: 4px;
  }

  .mh-tabs span.is-on {
    background: var(--accent-soft);
    color: var(--accent-text);
    font-weight: 600;
  }

  .mh-rows {
    display: grid;
    gap: 4px;
  }

  .mh-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 5px 6px;
    border-radius: var(--r-xs);
    background: var(--fill);
    font-size: 9px;
    color: var(--text-2);
  }

  .mh-pill {
    width: 18px;
    height: 10px;
    border-radius: 99px;
    background: var(--accent);
  }

  .mh-val {
    width: 28px;
    height: 8px;
    border-radius: 4px;
    background: var(--fill-2);
  }

  .inside-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--s-2);
  }

  .inside-item {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 9px 10px;
    border-radius: var(--r-md);
    background: var(--fill);
    color: var(--accent-text);
  }

  .inside-item :global(svg) {
    flex: none;
    margin-top: 2px;
  }

  .inside-item strong {
    display: block;
    font-size: var(--t-caption);
    color: var(--text-1);
  }

  .inside-item span {
    font-size: 11px;
    color: var(--text-2);
    line-height: 1.3;
  }

  /* Config rows */
  .cfg-rows {
    display: grid;
  }

  .cfg-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-4);
    padding: 12px 0;
    border-top: var(--stroke-w) solid var(--hairline);
  }

  .cfg-row:first-child {
    padding-top: 0;
    border-top: none;
  }

  .cfg-row:last-child {
    padding-bottom: 0;
  }

  .cfg-meta {
    display: grid;
    gap: 2px;
    min-width: 0;
  }

  .cfg-meta strong {
    font-size: var(--t-callout);
    font-weight: 600;
    color: var(--text-1);
  }

  .target-val {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: var(--t-caption);
    font-weight: 600;
    color: var(--text-1);
    white-space: nowrap;
  }

  .key-btn kbd {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 88px;
    height: 32px;
    padding: 0 12px;
    font-size: var(--t-caption);
    cursor: pointer;
    transition: background-color var(--dur-1) var(--ease-out), color var(--dur-1) var(--ease-out);
  }

  .key-btn kbd.listening {
    background: var(--accent);
    color: var(--accent-ink);
    box-shadow: none;
  }

  .copy-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
    padding: 8px 8px 8px 14px;
    border-radius: var(--r-md);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
  }

  .copy-row code {
    font-size: var(--t-caption);
    color: var(--text-1);
  }

  @media (max-width: 900px) {
    .ov-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
