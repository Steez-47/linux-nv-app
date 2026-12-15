<script lang="ts">
  import {
    Activity,
    ArrowDownToLine,
    CheckCircle2,
    Monitor,
    Palette,
    SlidersHorizontal,
    Check,
    XCircle,
  } from '@lucide/svelte'
  import Modal from './Modal.svelte'
  import Segmented from './Segmented.svelte'
  import Slider from './Slider.svelte'
  import Toggle from './Toggle.svelte'
  import UpdateSettings from './UpdateSettings.svelte'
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
    { id: 'updates', label: 'Updates', icon: ArrowDownToLine },
  ]

  const TEMP_UNITS: { value: 'c' | 'f'; label: string }[] = [
    { value: 'c', label: '°C' },
    { value: 'f', label: '°F' },
  ]

</script>

<Modal open={app.settingsOpen} title="Settings" wide onclose={() => app.closeSettings()}>
  <div class="settings">
    <nav aria-label="Settings sections">
      {#each SECTIONS as sec (sec.id)}
        {@const Icon = sec.icon}
        <button aria-current={app.settingsSection === sec.id ? 'page' : undefined}
          onclick={() => (app.settingsSection = sec.id)}>
          <Icon size={16} />{sec.label}
        </button>
      {/each}
    </nav>

    {#if app.settingsSection === 'appearance'}
      <div class="pane">
        <h3>Theme</h3>
        <div class="swatches" role="group" aria-label="Theme">
          {#each STEEZ_THEMES as t (t.id)}
            {@const active = app.resolvedTheme === t.id}
            <button aria-pressed={active} onclick={() => app.setTheme(t.id)} title="{t.name} · {t.scheme}">
              <span data-theme={t.id} class="swatch">
                {#if active}<Check size={15} />{/if}
              </span>
              {t.name}
            </button>
          {/each}
        </div>
          <h3>Accessibility</h3>
          <div class="list">
            <div class="list-row">
              <span class="lbl">
                Reduce transparency
                <small>Use an opaque background in the in-game overlay.</small>
              </span>
              <Toggle
                checked={app.settings.reduceTransparency}
                ariaLabel="Reduce transparency"
                onchange={(v) => app.updateSettings({ reduceTransparency: v }, true)}
              />
            </div>
            <div class="list-row">
              <span class="lbl">
                Reduce motion
                <small>Turn off animations and transitions.</small>
              </span>
              <Toggle
                checked={app.settings.reduceMotion}
                ariaLabel="Reduce motion"
                onchange={(v) => app.updateSettings({ reduceMotion: v }, true)}
              />
            </div>
            <div class="list-row">
              <span class="lbl">
                Increase contrast
                <small>Make labels and dividers easier to see.</small>
              </span>
              <Toggle
                checked={Boolean(app.settings.highContrast)}
                ariaLabel="Increase contrast"
                onchange={(v) => app.updateSettings({ highContrast: v }, true)}
              />
            </div>
          </div>
        </div>
      {:else if app.settingsSection === 'telemetry'}
        <div class="pane">
          <h3>Polling & units</h3>
          <div class="list">
            <div class="list-row">
              <span class="lbl">
                Polling interval
                <small>Time between GPU readings.</small>
              </span>
              <Slider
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
                <small>Used throughout NV Control and the overlay.</small>
              </span>
              <Segmented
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
        <div class="pane">
          <h3>Window & startup</h3>
          <div class="list">
            <div class="list-row">
              <span class="lbl">
                Start minimized to tray
                <small>Launch silently without opening the window</small>
              </span>
              <Toggle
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
              <Toggle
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
              <Toggle
                checked={app.settings.autostart}
                ariaLabel="Launch on login"
                onchange={(v) => app.updateSettings({ autostart: v }, true)}
              />
            </div>
          </div>

          <h3>Automation</h3>
          <div class="list">
            <div class="list-row">
              <span class="lbl">
                Apply GPU tuning on startup
                <small>Restore saved power limits and offsets</small>
              </span>
              <Toggle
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
              <Toggle
                checked={app.settings.checkDlssUpdates}
                ariaLabel="Check for DLSS updates"
                onchange={(v) => app.updateSettings({ checkDlssUpdates: v }, true)}
              />
            </div>
          </div>
        </div>
      {:else if app.settingsSection === 'updates'}
        <div class="pane">
          <UpdateSettings />
        </div>
      {:else if app.settingsSection === 'system'}
        <div class="pane">
          {#if app.systemInfo}
            {@const sys = app.systemInfo}
            <h3>Host environment</h3>
            <div class="list">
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
            <div class="list">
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
</Modal>

<style>
  .settings { height: 100%; display: grid; grid-template-columns: 176px 1fr; }
  nav { padding: 14px 10px; border-right: 1px solid var(--hairline); background: var(--rail); }
  nav button {
    display: flex; align-items: center; gap: 11px; padding-inline: 12px; width: 100%;
    height: 37px; border-radius: 6px; color: var(--text-2); font-size: 13px; font-weight: 500; margin-bottom: 3px;
  }
  nav button:hover { color: var(--text-1); background: var(--fill); }
  nav button[aria-current] { color: var(--accent); background: var(--accent-soft); }
  .pane { min-width: 0; padding: 24px 26px; overflow: auto; }
  h3 { font-size: 15px; font-weight: 600; }
  h3:not(:first-child) { margin-top: 20px; }
  h3 + .row { gap: 16px; margin-block: 12px 24px; }
  .list { margin-top: 5px; }
  .tool-ico { color: var(--text-3); }
  .tool-ico.ok { color: var(--success); }
  .swatches {
    margin: 19px -6px 28px;
    display: grid;
    grid-template-columns: repeat(8, 1fr);
  }
  .swatches button {
    display: grid;
    justify-items: center;
    gap: 9px;
    padding: 4px 0;
    font-size: 11px;
    color: var(--text-2);
  }
  .swatch {
    display: grid; place-items: center;
    width: 38px; height: 38px; border-radius: 50%; color: var(--text-1);
    background: linear-gradient(135deg, var(--bg) 66%, var(--accent) 67%);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--text-1) 26%, transparent);
    outline-offset: 3px;
  }
  .swatches button:hover .swatch { outline: 1px solid var(--text-3); }
  .swatches button[aria-pressed="true"] { color: var(--text-1); font-weight: 610; }
  .swatches button[aria-pressed="true"] .swatch { outline: 2px solid var(--theme-ring); }
  .swatches { --theme-ring: var(--accent); }
</style>
