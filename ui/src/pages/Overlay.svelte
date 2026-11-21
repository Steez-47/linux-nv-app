<script lang="ts">
  import {
    AlertTriangle,
    Check,
    Copy,
    Eye,
    EyeOff,
    Gamepad2,
    Keyboard,
    Layers,
    Radio,
    Terminal,
  } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import GlassSegmented from '../components/GlassSegmented.svelte'
  import GlassSlider from '../components/GlassSlider.svelte'
  import GlassToggle from '../components/GlassToggle.svelte'
  import { api, errorMessage } from '../lib/api'
  import { app } from '../lib/stores/app.svelte'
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

  onMount(async () => {
    try {
      app.overlayStatus = await api.overlayStatus()
    } catch {
      // already fetched or unavailable
    }
  })

  function backendLabel(b: HotkeyBackend | undefined): string {
    if (b === 'portal') return 'XDG GlobalShortcuts Portal'
    if (b === 'x11') return 'X11 Global Shortcut'
    return 'External Desktop Shortcut'
  }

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
      <p class="page-subtitle">Transparent always-on-top HUD for live telemetry, per-game DLSS overrides, and quick GPU power tuning.</p>
    </div>

    <button type="button" class="btn btn-primary" disabled={toggling} onclick={toggleOverlayPreview}>
      {#if app.overlayStatus?.visible}
        <EyeOff size={15} />
        <span>Hide overlay</span>
      {:else}
        <Eye size={15} />
        <span>Preview overlay</span>
      {/if}
    </button>
  </div>

  <!-- Status Card -->
  <section class="status-card glass-card-strong">
    <div class="status-grid">
      <div class="status-cell">
        <span class="cell-label"><Radio size={12} /> Hotkey Backend</span>
        <div class="cell-val-row">
          <span class="cell-val">{backendLabel(app.overlayStatus?.backend)}</span>
          <span class="badge badge-accent">{app.overlayStatus?.backend ?? 'portal'}</span>
        </div>
      </div>

      <div class="status-cell">
        <span class="cell-label"><Layers size={12} /> Window State</span>
        <div class="cell-val-row">
          {#if app.overlayStatus?.visible}
            <span class="badge badge-success">Visible</span>
          {:else}
            <span class="badge">Hidden</span>
          {/if}
        </div>
      </div>

      <div class="status-cell">
        <span class="cell-label"><Gamepad2 size={12} /> Target Game</span>
        <div class="cell-val-row">
          <span class="cell-val">{app.overlayStatus?.activeGame?.name ?? 'None detected'}</span>
        </div>
      </div>
    </div>

    {#if app.overlayStatus?.warning}
      <div class="warning-box">
        <AlertTriangle size={15} />
        <span>{app.overlayStatus.warning}</span>
      </div>
    {/if}
  </section>

  <!-- Appearance & Controls -->
  <section class="settings-card glass-card">
    <header class="card-head">
      <h3>Overlay Behavior & Layout</h3>
    </header>

    <div class="row">
      <div class="meta">
        <div class="label">Toggle hotkey</div>
        <p class="desc">Global shortcut used to show or hide the overlay window.</p>
      </div>
      <div class="widget">
        <div class="recorder-wrap">
          <button
            type="button"
            class="hotkey-field mono"
            class:recording
            onclick={() => (recording = !recording)}
          >
            <Keyboard size={14} />
            <span>{recording ? 'Press keys… (Esc to cancel)' : app.settings.overlayHotkey}</span>
          </button>
        </div>
      </div>
    </div>

    <div class="row">
      <div class="meta">
        <div class="label">Screen position</div>
        <p class="desc">Where the glass overlay panel anchors on your display.</p>
      </div>
      <div class="widget">
        <GlassSegmented
          options={POSITIONS}
          value={app.settings.overlayPosition}
          ariaLabel="Overlay position"
          onchange={(v) => app.updateSettings({ overlayPosition: v })}
        />
      </div>
    </div>

    <div class="row">
      <div class="meta">
        <div class="label">Surface opacity</div>
        <p class="desc">Adjust frosted glass density over bright or dark game scenes.</p>
      </div>
      <div class="widget">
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
    </div>

    <div class="row">
      <div class="meta">
        <div class="label">Show live telemetry</div>
        <p class="desc">Display GPU temperature, utilization, power draw, and clocks inside the overlay.</p>
      </div>
      <div class="widget">
        <GlassToggle
          checked={app.settings.overlayShowTelemetry}
          ariaLabel="Show live telemetry in overlay"
          onchange={(v) => app.updateSettings({ overlayShowTelemetry: v })}
        />
      </div>
    </div>
  </section>

  <!-- External Fallback Command -->
  <section class="cmd-card glass-card">
    <div class="cmd-head">
      <Terminal size={15} />
      <div>
        <h3>Desktop Shortcut Command (Fallback)</h3>
        <p>Bind this command in KDE Plasma System Settings → Shortcuts or GNOME Keyboard Shortcuts if your compositor blocks global portals.</p>
      </div>
    </div>

    <div class="copy-row">
      <code class="mono selectable">{app.overlayStatus?.toggleCommand ?? 'nv-control --toggle-overlay'}</code>
      <button type="button" class="btn btn-sm" onclick={copyCommand}>
        {#if copiedCmd}
          <Check size={13} />
          <span>Copied</span>
        {:else}
          <Copy size={13} />
          <span>Copy command</span>
        {/if}
      </button>
    </div>
  </section>
</div>

<style>
  .overlay-page {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .status-card {
    padding: 18px 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .status-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 14px;
  }

  .status-cell {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .cell-label {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-3);
  }

  .cell-val-row {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .cell-val {
    font-size: 13.5px;
    font-weight: 600;
    color: var(--text);
  }

  .warning-box {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 11px 14px;
    border-radius: var(--radius-sm);
    background: rgb(255 184 77 / 0.12);
    border: 1px solid rgb(255 184 77 / 0.32);
    font-size: 12.5px;
    color: var(--text);
    line-height: 1.45;
  }

  .settings-card {
    padding: 0;
  }

  .card-head {
    padding: 13px 18px 9px;
    border-bottom: 1px solid var(--divider);
  }

  .card-head h3 {
    font-size: 11.5px;
    font-weight: 660;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--text-2);
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 18px;
    padding: 14px 18px;
    border-bottom: 1px solid var(--divider);
  }

  .row:last-child {
    border-bottom: none;
  }

  .meta {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .label {
    font-size: 13.5px;
    font-weight: 560;
    color: var(--text);
  }

  .desc {
    font-size: 12px;
    color: var(--text-2);
  }

  .widget {
    flex-shrink: 0;
  }

  .hotkey-field {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 36px;
    padding: 0 14px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--glass-border);
    background: var(--surface-input);
    color: var(--text);
    font-size: 12.5px;
    font-weight: 600;
    cursor: pointer;
    transition:
      border-color var(--dur-fast),
      box-shadow var(--dur-fast),
      background var(--dur-fast);
  }

  .hotkey-field:hover {
    border-color: var(--glass-highlight);
    background: var(--glass-bg-hover);
  }

  .hotkey-field.recording {
    border-color: rgb(var(--accent-rgb) / 0.85);
    box-shadow: 0 0 0 3px rgb(var(--accent-rgb) / 0.22);
    color: var(--accent);
  }

  .cmd-card {
    padding: 18px 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .cmd-head {
    display: flex;
    align-items: flex-start;
    gap: 10px;
  }

  .cmd-head h3 {
    font-size: 14.5px;
    font-weight: 630;
  }

  .cmd-head p {
    margin-top: 3px;
    font-size: 12.5px;
    color: var(--text-2);
  }

  .copy-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 9px 10px 9px 14px;
    border-radius: var(--radius-sm);
    background: var(--surface-input);
    border: 1px solid var(--glass-border);
  }

  .copy-row code {
    font-size: 12.5px;
    color: var(--text);
  }

  @media (max-width: 820px) {
    .status-grid {
      grid-template-columns: 1fr;
    }

    .row {
      flex-direction: column;
      align-items: flex-start;
    }
  }
</style>
