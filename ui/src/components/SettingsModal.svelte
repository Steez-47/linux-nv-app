<script lang="ts">
  import {
    Activity,
    CheckCircle2,
    Monitor,
    Palette,
    SlidersHorizontal,
    X,
    XCircle,
  } from '@lucide/svelte'
  import GlassSegmented from './GlassSegmented.svelte'
  import GlassSlider from './GlassSlider.svelte'
  import GlassToggle from './GlassToggle.svelte'
  import { app, STEEZ_THEMES, type SettingsSection } from '../lib/stores/app.svelte'

  interface SectionItem {
    id: SettingsSection
    label: string
    icon: typeof Palette
  }

  const SECTIONS: SectionItem[] = [
    { id: 'appearance', label: 'Appearance', icon: Palette },
    { id: 'telemetry', label: 'Telemetry', icon: Activity },
    { id: 'behavior', label: 'Behavior', icon: SlidersHorizontal },
    { id: 'system', label: 'System', icon: Monitor },
  ]

  const TEMP_UNITS: { value: 'c' | 'f'; label: string }[] = [
    { value: 'c', label: '°C' },
    { value: 'f', label: '°F' },
  ]

  let navEl = $state<HTMLElement | null>(null)
  let itemEls = $state<(HTMLButtonElement | null)[]>([])
  let thumbTop = $state(0)
  let thumbHeight = $state(38)
  let thumbReady = $state(false)

  const activeIdx = $derived(
    Math.max(0, SECTIONS.findIndex((s) => s.id === app.settingsSection)),
  )

  function syncThumb() {
    const btn = itemEls[activeIdx]
    if (!btn) return
    thumbTop = btn.offsetTop
    thumbHeight = btn.offsetHeight
    thumbReady = true
  }

  $effect(() => {
    if (!app.settingsOpen) return
    void activeIdx
    requestAnimationFrame(() => syncThumb())

    function onKey(e: KeyboardEvent) {
      if (e.key === 'Escape') app.closeSettings()
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  })
</script>

<!-- STZ 6.1.01 + 4.1.01 + 7.1.01 · Exact SVP / SIV Settings dialog -->
{#if app.settingsOpen}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="set-backdrop"
    onmousedown={(e) => {
      if (e.target === e.currentTarget) app.closeSettings()
    }}
  >
    <div class="dialog ov-card settings" role="dialog" aria-modal="true" aria-labelledby="set-dlg-title">
      <header class="set-head">
        <h2 id="set-dlg-title">Settings</h2>
        <button
          type="button"
          class="icon-btn icon-btn--sm pressable"
          aria-label="Close settings"
          onclick={() => app.closeSettings()}
        >
          <X size={16} />
        </button>
      </header>

      <div class="set-body">
        <nav bind:this={navEl} class="mini-side" aria-label="Settings sections">
          {#if thumbReady}
            <span
              class="liquid-thumb"
              style="transform: translateY({thumbTop}px); height: {thumbHeight}px"
              aria-hidden="true"
            ></span>
          {/if}
          {#each SECTIONS as sec, idx (sec.id)}
            {@const Icon = sec.icon}
            <button
              bind:this={itemEls[idx]}
              type="button"
              aria-current={app.settingsSection === sec.id ? 'true' : undefined}
              onclick={() => (app.settingsSection = sec.id)}
            >
              <Icon size={17} />
              <span>{sec.label}</span>
            </button>
          {/each}
        </nav>

        <div class="set-panes nv-scroll">
          {#if app.settingsSection === 'appearance'}
            <div class="set-pane">
              <h3>Theme</h3>
              <div class="row theme-pills">
                {#each STEEZ_THEMES as t (t.id)}
                  {@const active = app.resolvedTheme === t.id}
                  <button
                    type="button"
                    class="btn btn--sm pressable"
                    class:btn--filled={active}
                    class:btn--glass={!active}
                    aria-pressed={active}
                    onclick={(e) => app.setTheme(t.id, e.currentTarget)}
                  >
                    <span class="pill-dot" style="--a: {t.swatchA}; --b: {t.swatchB}"></span>
                    <span>{t.name}</span>
                  </button>
                {/each}
              </div>
              <p class="caption">Noir is the default monochrome look. Every theme keeps the same controls.</p>

              <h3>Accessibility</h3>
              <div class="list nv-list">
                <div class="list-row">
                  <span class="lbl">
                    Reduce transparency
                    <small>Glass becomes solid</small>
                  </span>
                  <GlassToggle
                    checked={app.settings.reduceTransparency}
                    ariaLabel="Reduce transparency"
                    onchange={(v) => app.updateSettings({ reduceTransparency: v }, true)}
                  />
                </div>
                <div class="list-row">
                  <span class="lbl">
                    Reduce motion
                    <small>Springs and drifts stop</small>
                  </span>
                  <GlassToggle
                    checked={app.settings.reduceMotion}
                    ariaLabel="Reduce motion"
                    onchange={(v) => app.updateSettings({ reduceMotion: v }, true)}
                  />
                </div>
                <div class="list-row">
                  <span class="lbl">
                    Increase contrast
                    <small>Stronger text and edges</small>
                  </span>
                  <GlassToggle
                    checked={Boolean(app.settings.highContrast)}
                    ariaLabel="Increase contrast"
                    onchange={(v) => app.updateSettings({ highContrast: v }, true)}
                  />
                </div>
              </div>
            </div>
          {:else if app.settingsSection === 'telemetry'}
            <div class="set-pane">
              <h3>Polling & units</h3>
              <div class="list nv-list">
                <div class="list-row">
                  <span class="lbl">
                    Polling interval
                    <small>How often NVML metrics refresh</small>
                  </span>
                  <GlassSlider
                    value={app.settings.telemetryIntervalMs}
                    min={250}
                    max={5000}
                    step={250}
                    unit="ms"
                    ariaLabel="Polling interval"
                    onchange={(v) => app.updateSettings({ telemetryIntervalMs: v }, true)}
                  />
                </div>
                <div class="list-row">
                  <span class="lbl">
                    Temperature unit
                    <small>Used on dashboard and overlay</small>
                  </span>
                  <GlassSegmented
                    options={TEMP_UNITS}
                    value={app.settings.temperatureUnit}
                    size="sm"
                    ariaLabel="Temperature unit"
                    onchange={(v) => app.updateSettings({ temperatureUnit: v }, true)}
                  />
                </div>
              </div>
            </div>
          {:else if app.settingsSection === 'behavior'}
            <div class="set-pane">
              <h3>Window & startup</h3>
              <div class="list nv-list">
                <div class="list-row">
                  <span class="lbl">
                    Start minimized to tray
                    <small>Launch silently without opening the window</small>
                  </span>
                  <GlassToggle
                    checked={app.settings.startMinimized}
                    ariaLabel="Start minimized to tray"
                    onchange={(v) => app.updateSettings({ startMinimized: v }, true)}
                  />
                </div>
                <div class="list-row">
                  <span class="lbl">
                    Close to system tray
                    <small>Keep running for overlay hotkeys</small>
                  </span>
                  <GlassToggle
                    checked={app.settings.closeToTray}
                    ariaLabel="Close to system tray"
                    onchange={(v) => app.updateSettings({ closeToTray: v }, true)}
                  />
                </div>
                <div class="list-row">
                  <span class="lbl">
                    Launch on login
                    <small>Create an XDG autostart entry</small>
                  </span>
                  <GlassToggle
                    checked={app.settings.autostart}
                    ariaLabel="Launch on login"
                    onchange={(v) => app.updateSettings({ autostart: v }, true)}
                  />
                </div>
              </div>

              <h3>Automation</h3>
              <div class="list nv-list">
                <div class="list-row">
                  <span class="lbl">
                    Apply GPU tuning on startup
                    <small>Restore saved power limits and offsets</small>
                  </span>
                  <GlassToggle
                    checked={app.settings.applyGpuOnStart}
                    ariaLabel="Apply GPU tuning on startup"
                    onchange={(v) => app.updateSettings({ applyGpuOnStart: v }, true)}
                  />
                </div>
                <div class="list-row">
                  <span class="lbl">
                    Check for DLSS updates
                    <small>Fetch newer official DLL releases</small>
                  </span>
                  <GlassToggle
                    checked={app.settings.checkDlssUpdates}
                    ariaLabel="Check for DLSS updates"
                    onchange={(v) => app.updateSettings({ checkDlssUpdates: v }, true)}
                  />
                </div>
              </div>
            </div>
          {:else if app.settingsSection === 'system'}
            <div class="set-pane">
              {#if app.systemInfo}
                {@const sys = app.systemInfo}
                <h3>Host environment</h3>
                <div class="list nv-list">
                  <div class="list-row">
                    <span class="lbl">Distribution</span>
                    <span class="val">{sys.distro}</span>
                  </div>
                  <div class="list-row">
                    <span class="lbl">Desktop</span>
                    <span class="val">{sys.desktop ?? 'Unknown'} · {sys.sessionType}</span>
                  </div>
                  <div class="list-row">
                    <span class="lbl">NVIDIA driver</span>
                    <span class="val mono">{sys.driverVersion ?? 'Not detected'}</span>
                  </div>
                  <div class="list-row">
                    <span class="lbl">Kernel</span>
                    <span class="val mono">{sys.kernel}</span>
                  </div>
                </div>

                {#if sys.protonVersions.length > 0}
                  <h3>Proton runtimes</h3>
                  <div class="row">
                    {#each sys.protonVersions as pv}
                      <span class="badge mono">{pv}</span>
                    {/each}
                  </div>
                {/if}

                <h3>Companion tools</h3>
                <div class="list nv-list">
                  {#each sys.tools as tool (tool.name)}
                    <div class="list-row">
                      <span class="tool-ico" class:ok={tool.installed}>
                        {#if tool.installed}
                          <CheckCircle2 size={15} />
                        {:else}
                          <XCircle size={15} />
                        {/if}
                      </span>
                      <span class="lbl">
                        {tool.name}
                        <small class="mono">{tool.path ?? 'Not installed'}</small>
                      </span>
                      <span class="val mono">{tool.version ?? (tool.installed ? 'Installed' : 'Missing')}</span>
                    </div>
                  {/each}
                </div>
              {:else}
                <p class="caption">System details unavailable.</p>
              {/if}
            </div>
          {/if}
        </div>
      </div>
    </div>
  </div>
{/if}

<style>
  .set-backdrop {
    position: fixed;
    inset: 0;
    z-index: 80;
    background: hsl(var(--shade) / 0.42);
    -webkit-backdrop-filter: blur(6px);
    backdrop-filter: blur(6px);
    display: grid;
    place-items: center;
    padding: var(--s-4);
    animation: fadeIn var(--dur-2) var(--ease-out) both;
  }

  @keyframes fadeIn {
    from {
      opacity: 0;
    }
  }

  .dialog.settings {
    width: min(780px, calc(100vw - 24px));
    height: min(560px, calc(100vh - 24px));
    display: grid;
    grid-template-rows: auto 1fr;
    gap: var(--s-4);
    padding: var(--s-5);
    opacity: 1;
    transform: none;
    filter: none;
    animation: dlgRise var(--dur-3) var(--spring) both;
  }

  @keyframes dlgRise {
    from {
      opacity: 0;
      transform: scale(0.93) translateY(10px);
      filter: blur(6px);
    }
  }

  .set-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .set-head h2 {
    margin: 0;
  }

  .set-body {
    display: grid;
    grid-template-columns: 192px 1fr;
    gap: var(--s-5);
    min-height: 0;
  }

  .set-body .mini-side {
    align-content: start;
    height: max-content;
  }

  .set-panes {
    overflow: auto;
    min-height: 0;
    padding-right: 4px;
  }

  .set-pane {
    display: grid;
    gap: var(--s-3);
    align-content: start;
    animation: paneIn var(--dur-2) var(--ease-out) both;
  }

  @keyframes paneIn {
    from {
      opacity: 0;
      transform: translateY(4px);
    }
  }

  .set-pane h3 {
    font-family: var(--font-body);
    font-size: 11px;
    font-weight: 600;
    color: var(--text-3);
    text-transform: uppercase;
    letter-spacing: 0.06em;
    margin: var(--s-2) 0 calc(var(--s-1) * -1);
  }

  .set-pane h3:first-child {
    margin-top: 0;
  }

  .theme-pills {
    gap: var(--s-2);
  }

  .pill-dot {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: conic-gradient(from 210deg, var(--a), var(--b), var(--a));
    box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.18);
    flex: none;
  }

  .tool-ico {
    display: inline-grid;
    place-items: center;
    color: var(--text-3);
    flex: none;
  }

  .tool-ico.ok {
    color: var(--success);
  }

  .set-pane .list-row {
    min-height: 50px;
    padding: 8px var(--s-3);
  }

  .set-pane .list-row + .list-row::before {
    left: var(--s-3);
  }

  @media (max-width: 680px) {
    .set-body {
      grid-template-columns: 1fr;
    }

    .set-body .mini-side {
      display: flex;
      overflow: auto;
      max-width: none;
    }
  }
</style>
