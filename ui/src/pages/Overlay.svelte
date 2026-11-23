<script lang="ts">
  import { AlertTriangle, Check, Copy, Eye, EyeOff } from '@lucide/svelte'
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
      // ignore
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
      <p class="page-subtitle">Always-on-top HUD for live telemetry, per-game DLSS overrides, and GPU tuning.</p>
    </div>

    <button type="button" class="btn btn--filled btn--sm pressable" disabled={toggling} onclick={toggleOverlayPreview}>
      {#if app.overlayStatus?.visible}
        <EyeOff size={15} />
        <span>Hide overlay</span>
      {:else}
        <Eye size={15} />
        <span>Preview overlay</span>
      {/if}
    </button>
  </div>

  <section class="glass ov-sheet">
    <div class="sec-block">
      <h3 class="sec-heading">Status</h3>
      <div class="list nv-list">
        <div class="list-row">
          <span class="lbl">Hotkey backend</span>
          <span class="val">{backendLabel(app.overlayStatus?.backend)}</span>
        </div>
        <div class="list-row">
          <span class="lbl">Window state</span>
          {#if app.overlayStatus?.visible}
            <span class="badge tone-ok"><span class="dot live"></span>Visible</span>
          {:else}
            <span class="badge">Hidden</span>
          {/if}
        </div>
        <div class="list-row">
          <span class="lbl">Target game</span>
          <span class="val">{app.overlayStatus?.activeGame?.name ?? 'None detected'}</span>
        </div>
      </div>
    </div>

    {#if app.overlayStatus?.warning}
      <div class="banner tone-warn">
        <AlertTriangle size={18} />
        <div>
          <strong>Compositor note</strong>
          <p>{app.overlayStatus.warning}</p>
        </div>
      </div>
    {/if}

    <div class="sec-block">
      <h3 class="sec-heading">Behavior & layout</h3>
      <div class="list nv-list">
        <div class="list-row">
          <span class="lbl">
            Toggle hotkey
            <small>Click the shortcut, then press a new key combination. Esc cancels.</small>
          </span>
          <button type="button" class="key-btn pressable" onclick={() => (recording = !recording)}>
            <kbd class:listening={recording}>
              {recording ? 'Press keys…' : app.settings.overlayHotkey}
            </kbd>
          </button>
        </div>

        <div class="list-row">
          <span class="lbl">
            Screen position
            <small>Where the overlay anchors on your display.</small>
          </span>
          <GlassSegmented
            options={POSITIONS}
            value={app.settings.overlayPosition}
            size="sm"
            ariaLabel="Overlay position"
            onchange={(v) => app.updateSettings({ overlayPosition: v })}
          />
        </div>

        <div class="list-row">
          <span class="lbl">
            Surface opacity
            <small>Adjust panel density over game scenes.</small>
          </span>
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

        <div class="list-row">
          <span class="lbl">
            Show live telemetry
            <small>Display temperature, load, power draw, and clocks.</small>
          </span>
          <GlassToggle
            checked={app.settings.overlayShowTelemetry}
            ariaLabel="Show live telemetry in overlay"
            onchange={(v) => app.updateSettings({ overlayShowTelemetry: v })}
          />
        </div>
      </div>
    </div>

    <div class="sec-block">
      <h3 class="sec-heading">Desktop shortcut fallback</h3>
      <div class="list nv-list">
        <div class="list-row">
          <span class="lbl">
            Toggle command
            <small class="mono selectable">{app.overlayStatus?.toggleCommand ?? 'nv-control --toggle-overlay'}</small>
          </span>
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
      </div>
    </div>
  </section>
</div>

<style>
  .overlay-page {
    max-width: 820px;
    margin: 0 auto;
    display: grid;
    gap: var(--s-4);
  }

  .ov-sheet {
    padding: var(--s-5);
    border-radius: var(--r-xl);
    display: grid;
    gap: var(--s-4);
  }

  .sec-block {
    display: grid;
    gap: 2px;
  }

  .key-btn kbd {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 84px;
    height: 30px;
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

  @media (max-width: 720px) {
    .nv-list .list-row {
      flex-direction: column;
      align-items: flex-start;
    }
  }
</style>
