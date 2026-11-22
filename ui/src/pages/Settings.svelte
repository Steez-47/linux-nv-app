<script lang="ts">
  import {
    Check,
    CheckCircle2,
    Monitor,
    Palette,
    XCircle,
  } from '@lucide/svelte'
  import GlassSegmented from '../components/GlassSegmented.svelte'
  import GlassSlider from '../components/GlassSlider.svelte'
  import GlassToggle from '../components/GlassToggle.svelte'
  import { app } from '../lib/stores/app.svelte'
  import type { ThemeMode } from '../lib/types'

  const THEME_OPTIONS: { value: ThemeMode; label: string }[] = [
    { value: 'system', label: 'System' },
    { value: 'dark', label: 'Dark' },
    { value: 'light', label: 'Light' },
  ]

  const TEMP_UNITS: { value: 'c' | 'f'; label: string }[] = [
    { value: 'c', label: '°C Celsius' },
    { value: 'f', label: '°F Fahrenheit' },
  ]

  const SWATCHES = [
    { name: 'NVIDIA Green', hex: '#76b900' },
    { name: 'Emerald', hex: '#10b981' },
    { name: 'Cyan', hex: '#06b6d4' },
    { name: 'Sapphire', hex: '#3b82f6' },
    { name: 'Violet', hex: '#8b5cf6' },
    { name: 'Rose', hex: '#f43f5e' },
    { name: 'Amber', hex: '#f59e0b' },
  ]
</script>

<div class="settings-page page-enter">
  <div class="page-header">
    <div>
      <h1 class="page-title">Settings</h1>
      <p class="page-subtitle">Personalize liquid-glass appearance, telemetry polling, startup behavior, and inspect system dependencies.</p>
    </div>
  </div>

  <!-- Appearance -->
  <section class="group glass-card stagger-item" style="--i: 0">
    <header class="group-head">
      <h3>Appearance</h3>
    </header>

    <div class="row">
      <div class="meta">
        <div class="label">Theme</div>
        <p class="desc">Match your desktop color scheme or lock to dark/light glass.</p>
      </div>
      <div class="widget">
        <GlassSegmented
          options={THEME_OPTIONS}
          value={app.settings.theme}
          ariaLabel="Theme mode"
          onchange={(v) => app.updateSettings({ theme: v })}
        />
      </div>
    </div>

    <div class="row">
      <div class="meta">
        <div class="label">Accent color</div>
        <p class="desc">Tints ambient refraction, active highlights, toggles, and telemetry arcs.</p>
      </div>
      <div class="widget swatches">
        {#each SWATCHES as sw (sw.hex)}
          {@const selected = app.settings.accentColor.toLowerCase() === sw.hex.toLowerCase()}
          <button
            type="button"
            class="swatch"
            class:selected
            title={sw.name}
            aria-label={sw.name}
            style="background: {sw.hex}"
            onclick={() => app.updateSettings({ accentColor: sw.hex })}
          >
            {#if selected}
              <Check size={13} strokeWidth={3} />
            {/if}
          </button>
        {/each}

        <label class="custom-color" title="Custom accent color">
          <Palette size={13} />
          <span class="mono">{app.settings.accentColor.toUpperCase()}</span>
          <input
            type="color"
            value={app.settings.accentColor}
            onchange={(e) => app.updateSettings({ accentColor: (e.currentTarget as HTMLInputElement).value })}
          />
        </label>
      </div>
    </div>

    <div class="row">
      <div class="meta">
        <div class="label">Performance mode (reduced effects)</div>
        <p class="desc">Disable all translucency, blur, ambient gradients, and transitions for minimal GPU/CPU overhead.</p>
      </div>
      <div class="widget">
        <GlassToggle
          checked={app.settings.reduceTransparency && app.settings.reduceMotion}
          ariaLabel="Performance mode (reduced effects)"
          onchange={(v) => app.updateSettings({ reduceTransparency: v, reduceMotion: v })}
        />
      </div>
    </div>

    <div class="row">
      <div class="meta">
        <div class="label">Reduce transparency</div>
        <p class="desc">Use solid, high-contrast surfaces and disable remaining popover blur and ambient glow.</p>
      </div>
      <div class="widget">
        <GlassToggle
          checked={app.settings.reduceTransparency}
          ariaLabel="Reduce transparency"
          onchange={(v) => app.updateSettings({ reduceTransparency: v })}
        />
      </div>
    </div>

    <div class="row">
      <div class="meta">
        <div class="label">Reduce motion</div>
        <p class="desc">Disable spring transitions, gauge easing, and page entrance animations.</p>
      </div>
      <div class="widget">
        <GlassToggle
          checked={app.settings.reduceMotion}
          ariaLabel="Reduce motion"
          onchange={(v) => app.updateSettings({ reduceMotion: v })}
        />
      </div>
    </div>
  </section>

  <!-- Telemetry & Units -->
  <section class="group glass-card stagger-item" style="--i: 1">
    <header class="group-head">
      <h3>Telemetry & Units</h3>
    </header>

    <div class="row">
      <div class="meta">
        <div class="label">Telemetry polling interval</div>
        <p class="desc">How frequently NVML metrics refresh across the dashboard and overlay.</p>
      </div>
      <div class="widget">
        <GlassSlider
          value={app.settings.telemetryIntervalMs}
          min={250}
          max={5000}
          step={250}
          unit="ms"
          ariaLabel="Telemetry polling interval"
          onchange={(v) => app.updateSettings({ telemetryIntervalMs: v })}
        />
      </div>
    </div>

    <div class="row">
      <div class="meta">
        <div class="label">Temperature unit</div>
        <p class="desc">Display GPU thermal readings in Celsius or Fahrenheit.</p>
      </div>
      <div class="widget">
        <GlassSegmented
          options={TEMP_UNITS}
          value={app.settings.temperatureUnit}
          ariaLabel="Temperature unit"
          onchange={(v) => app.updateSettings({ temperatureUnit: v })}
        />
      </div>
    </div>
  </section>

  <!-- Behavior & Startup -->
  <section class="group glass-card stagger-item" style="--i: 2">
    <header class="group-head">
      <h3>Behavior & Startup</h3>
    </header>

    <div class="row">
      <div class="meta">
        <div class="label">Start minimized to tray</div>
        <p class="desc">Launch silently in the background without opening the main window.</p>
      </div>
      <div class="widget">
        <GlassToggle
          checked={app.settings.startMinimized}
          ariaLabel="Start minimized"
          onchange={(v) => app.updateSettings({ startMinimized: v })}
        />
      </div>
    </div>

    <div class="row">
      <div class="meta">
        <div class="label">Close to system tray</div>
        <p class="desc">Keep NV Control running for hotkeys and overlay when closing the window.</p>
      </div>
      <div class="widget">
        <GlassToggle
          checked={app.settings.closeToTray}
          ariaLabel="Close to system tray"
          onchange={(v) => app.updateSettings({ closeToTray: v })}
        />
      </div>
    </div>

    <div class="row">
      <div class="meta">
        <div class="label">Launch automatically on login</div>
        <p class="desc">Register an XDG autostart desktop entry for your session.</p>
      </div>
      <div class="widget">
        <GlassToggle
          checked={app.settings.autostart}
          ariaLabel="Launch on login"
          onchange={(v) => app.updateSettings({ autostart: v })}
        />
      </div>
    </div>

    <div class="row">
      <div class="meta">
        <div class="label">Apply GPU tuning on startup</div>
        <p class="desc">Restore saved power limits, clock offsets, and fan targets when NV Control launches.</p>
      </div>
      <div class="widget">
        <GlassToggle
          checked={app.settings.applyGpuOnStart}
          ariaLabel="Apply GPU tuning on startup"
          onchange={(v) => app.updateSettings({ applyGpuOnStart: v })}
        />
      </div>
    </div>

    <div class="row">
      <div class="meta">
        <div class="label">Check for DLSS library updates</div>
        <p class="desc">Periodically query NVIDIA's official DLSS repository for newer DLL releases.</p>
      </div>
      <div class="widget">
        <GlassToggle
          checked={app.settings.checkDlssUpdates}
          ariaLabel="Check for DLSS updates"
          onchange={(v) => app.updateSettings({ checkDlssUpdates: v })}
        />
      </div>
    </div>
  </section>

  <!-- System Info Card -->
  {#if app.systemInfo}
    {@const sys = app.systemInfo}
    <section class="group glass-card stagger-item" style="--i: 3">
      <header class="group-head sys-head">
        <div class="sys-title">
          <Monitor size={14} />
          <h3>System Information</h3>
        </div>
        <span class="badge badge-info mono">{sys.sessionType}</span>
      </header>

      <div class="sys-grid">
        <div class="sys-item">
          <span class="sys-label">Distribution</span>
          <span class="sys-val">{sys.distro}</span>
        </div>
        <div class="sys-item">
          <span class="sys-label">Desktop</span>
          <span class="sys-val">{sys.desktop ?? 'Unknown'}</span>
        </div>
        <div class="sys-item">
          <span class="sys-label">NVIDIA Driver</span>
          <span class="sys-val mono">{sys.driverVersion ?? 'Not detected'}</span>
        </div>
        <div class="sys-item">
          <span class="sys-label">Kernel</span>
          <span class="sys-val mono">{sys.kernel}</span>
        </div>
      </div>

      {#if sys.protonVersions.length > 0}
        <div class="proton-row">
          <span class="sys-label">Detected Proton Runtimes</span>
          <div class="proton-chips">
            {#each sys.protonVersions as pv}
              <span class="badge mono">{pv}</span>
            {/each}
          </div>
        </div>
      {/if}

      <div class="tools-section">
        <span class="sys-label">Companion Tools</span>
        <div class="tools-grid">
          {#each sys.tools as tool (tool.name)}
            <div class="tool-tile" class:missing={!tool.installed}>
              <div class="tool-top">
                <span class="tool-icon">
                  {#if tool.installed}
                    <CheckCircle2 size={14} />
                  {:else}
                    <XCircle size={14} />
                  {/if}
                </span>
                <span class="tool-name">{tool.name}</span>
                {#if tool.version}
                  <span class="tool-ver mono">{tool.version}</span>
                {/if}
              </div>
              <div class="tool-path mono">{tool.path ?? 'Not installed'}</div>
            </div>
          {/each}
        </div>
      </div>
    </section>
  {/if}
</div>

<style>
  .settings-page {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .group {
    padding: 0;
  }

  .group-head {
    padding: 13px 18px 9px;
    border-bottom: 1px solid var(--divider);
  }

  .group-head h3 {
    font-size: 11.5px;
    font-weight: 660;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--text-2);
  }

  .sys-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .sys-title {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    color: var(--text-2);
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 18px;
    padding: 13px 18px;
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

  .swatches {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .swatch {
    width: 26px;
    height: 26px;
    border-radius: 50%;
    border: 2px solid rgb(255 255 255 / 0.25);
    color: #0b0f05;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    box-shadow: 0 2px 8px rgb(0 0 0 / 0.3);
    transition:
      transform var(--dur-fast) var(--ease-spring),
      border-color var(--dur-fast);
  }

  .swatch:hover {
    transform: scale(1.12);
  }

  .swatch.selected {
    border-color: #ffffff;
    transform: scale(1.1);
  }

  .custom-color {
    position: relative;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 10px;
    border-radius: 999px;
    border: 1px solid var(--glass-border);
    background: var(--surface-pill);
    color: var(--text-2);
    font-size: 11.5px;
    cursor: pointer;
  }

  .custom-color:hover {
    background: var(--glass-bg-hover);
    color: var(--text);
  }

  .custom-color input[type='color'] {
    position: absolute;
    inset: 0;
    opacity: 0;
    cursor: pointer;
  }

  .sys-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 14px;
    padding: 16px 18px;
    border-bottom: 1px solid var(--divider);
  }

  .sys-item {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .sys-label {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-3);
  }

  .sys-val {
    font-size: 13px;
    font-weight: 560;
    color: var(--text);
  }

  .proton-row {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 14px 18px;
    border-bottom: 1px solid var(--divider);
  }

  .proton-chips {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .tools-section {
    padding: 14px 18px 18px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .tools-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(195px, 1fr));
    gap: 10px;
  }

  .tool-tile {
    padding: 10px 12px;
    border-radius: var(--radius-sm);
    background: var(--surface-subtle);
    border: 1px solid var(--divider);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .tool-tile.missing {
    opacity: 0.55;
  }

  .tool-top {
    display: flex;
    align-items: center;
    gap: 7px;
  }

  .tool-icon {
    display: inline-flex;
    color: var(--success);
  }

  .tool-tile.missing .tool-icon {
    color: var(--text-3);
  }

  .tool-name {
    font-size: 12.5px;
    font-weight: 600;
    color: var(--text);
    flex: 1;
  }

  .tool-ver {
    font-size: 11px;
    color: var(--text-2);
  }

  .tool-path {
    font-size: 11px;
    color: var(--text-3);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  @media (max-width: 820px) {
    .row {
      flex-direction: column;
      align-items: flex-start;
    }

    .sys-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
