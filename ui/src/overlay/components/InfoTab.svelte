<script lang="ts">
  import type { GpuInfo, OverlayStatus, SystemInfo } from '../../lib/types'
  import OverlayIcon from './OverlayIcon.svelte'

  let {
    status,
    systemInfo,
    gpu,
    onOpenMain,
    onToast,
  }: {
    status: OverlayStatus | null
    systemInfo: SystemInfo | null
    gpu: GpuInfo | null
    onOpenMain: () => void
    onToast: (kind: 'error' | 'info' | 'success', msg: string) => void
  } = $props()

  let copied = $state(false)

  let hotkeyParts = $derived(
    (status?.hotkey ?? 'Alt+Z')
      .split('+')
      .map((s) => s.trim())
      .filter(Boolean),
  )

  let backendLabel = $derived.by(() => {
    switch (status?.backend) {
      case 'portal':
        return 'XDG GlobalShortcuts Portal'
      case 'x11':
        return 'X11 Global Shortcut'
      case 'external':
        return 'External DE Shortcut'
      default:
        return 'Overlay Shortcut'
    }
  })

  async function copyCommand() {
    const cmd = status?.toggleCommand ?? 'nv-control --toggle-overlay'
    try {
      await navigator.clipboard.writeText(cmd)
      copied = true
      setTimeout(() => (copied = false), 1500)
      onToast('success', 'Toggle command copied')
    } catch {
      onToast('info', cmd)
    }
  }
</script>

<div class="ov-tab-pane">
  <!-- Hotkey card -->
  <section class="ov-card">
    <div class="ov-card-head">
      <span class="ov-card-title">
        <OverlayIcon name="keyboard" size={14} />
        <span>Overlay Hotkey</span>
      </span>
      <span class="ov-backend-pill">{backendLabel}</span>
    </div>

    <div class="ov-hotkey-row">
      <div class="ov-kbd-group">
        {#each hotkeyParts as part, i (part + i)}
          {#if i > 0}<span class="ov-kbd-plus">+</span>{/if}
          <kbd class="ov-kbd">{part}</kbd>
        {/each}
      </div>
      <span class="ov-hotkey-hint">Toggle HUD anytime</span>
    </div>

    <div class="ov-cmd-row">
      <code class="ov-cmd mono">{status?.toggleCommand ?? 'nv-control --toggle-overlay'}</code>
      <button
        type="button"
        class="ov-copy-btn ov-focusable"
        onclick={copyCommand}
        title="Copy CLI toggle command"
        aria-label="Copy CLI toggle command"
      >
        <OverlayIcon name={copied ? 'check' : 'copy'} size={12} />
      </button>
    </div>
  </section>

  <!-- Backend / Wayland warning -->
  {#if status?.warning}
    <section class="ov-warn-card">
      <OverlayIcon name="alert-triangle" size={15} class="ov-warn-ico" />
      <div class="ov-warn-body">
        <strong>Compositor Notice</strong>
        <p>{status.warning}</p>
      </div>
    </section>
  {:else if systemInfo?.sessionType === 'wayland'}
    <section class="ov-warn-card subtle">
      <OverlayIcon name="info" size={15} class="ov-warn-ico" />
      <div class="ov-warn-body">
        <strong>Wayland Session Notes</strong>
        <p>
          Overlay renders over borderless &amp; windowed games. Exclusive XWayland fullscreen or Gamescope sessions may cover it.
        </p>
      </div>
    </section>
  {/if}

  <!-- Open NV Control CTA -->
  <button
    type="button"
    class="ov-primary-cta ov-focusable"
    onclick={onOpenMain}
  >
    <OverlayIcon name="external-link" size={15} />
    <span>Open NV Control</span>
  </button>

  <!-- Navigation quick reference -->
  <section class="ov-card">
    <div class="ov-card-head">
      <span class="ov-card-title">Controls &amp; Navigation</span>
    </div>
    <div class="ov-nav-hints">
      <div class="ov-hint-item"><kbd>↑</kbd><kbd>↓</kbd><span>Move focus</span></div>
      <div class="ov-hint-item"><kbd>←</kbd><kbd>→</kbd><span>Adjust / cycle</span></div>
      <div class="ov-hint-item"><kbd>Q</kbd><kbd>E</kbd><span>Switch tabs</span></div>
      <div class="ov-hint-item"><kbd>Esc</kbd><span>Hide overlay</span></div>
    </div>
  </section>

  <!-- System summary -->
  <section class="ov-card">
    <div class="ov-card-head">
      <span class="ov-card-title">System</span>
    </div>
    <dl class="ov-sys-grid">
      <div>
        <dt>GPU</dt>
        <dd>{gpu?.name.replace('NVIDIA GeForce ', '') ?? '—'}</dd>
      </div>
      <div>
        <dt>Driver</dt>
        <dd class="mono">{systemInfo?.driverVersion ?? gpu?.driverVersion ?? '—'}</dd>
      </div>
      <div>
        <dt>Session</dt>
        <dd>{systemInfo?.sessionType ?? '—'}{systemInfo?.desktop ? ` · ${systemInfo.desktop}` : ''}</dd>
      </div>
      <div>
        <dt>Distro</dt>
        <dd>{systemInfo?.distro ?? '—'}</dd>
      </div>
    </dl>
  </section>
</div>

<style>
  .ov-tab-pane {
    display: flex;
    flex-direction: column;
    gap: 7px;
  }

  .ov-card {
    padding: 8px 10px;
    border-radius: 12px;
    background: var(--ov-surface);
    border: 1px solid var(--ov-border);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .ov-card-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .ov-card-title {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 11.5px;
    font-weight: 650;
    color: var(--text);
  }

  .ov-backend-pill {
    font-size: 9.5px;
    font-weight: 600;
    padding: 2px 7px;
    border-radius: 999px;
    background: rgb(var(--accent-rgb) / 0.14);
    border: 1px solid rgb(var(--accent-rgb) / 0.36);
    color: var(--text);
  }

  .ov-hotkey-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .ov-kbd-group {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }

  .ov-kbd-plus {
    font-size: 11px;
    color: var(--text-3);
  }

  .ov-kbd,
  .ov-nav-hints kbd {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 24px;
    padding: 3px 8px;
    border-radius: 7px;
    background: var(--ov-surface-sunk);
    border: 1px solid var(--ov-border-strong);
    box-shadow: 0 2px 0 rgb(0 0 0 / 0.25);
    font-family: var(--font-mono);
    font-size: 11px;
    font-weight: 700;
    color: var(--text);
  }

  .ov-hotkey-hint {
    font-size: 11px;
    color: var(--text-2);
  }

  .ov-cmd-row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 5px 8px;
    border-radius: 8px;
    background: var(--ov-surface-sunk);
    border: 1px solid var(--ov-border);
  }

  .ov-cmd {
    flex: 1;
    min-width: 0;
    font-size: 10.5px;
    color: var(--text-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .mono {
    font-family: var(--font-mono);
  }

  .ov-copy-btn {
    width: 24px;
    height: 24px;
    border-radius: 6px;
    border: 1px solid var(--ov-border);
    background: var(--ov-surface);
    color: var(--text-2);
    display: grid;
    place-items: center;
    cursor: pointer;
    flex-shrink: 0;
  }

  .ov-copy-btn:hover {
    color: var(--text);
    background: var(--ov-surface-hover);
  }

  .ov-warn-card {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 9px 11px;
    border-radius: 12px;
    border: 1px solid rgb(255 181 71 / 0.45);
    background: rgb(255 181 71 / 0.11);
  }

  .ov-warn-card :global(.ov-warn-ico) {
    color: var(--warning);
    flex-shrink: 0;
    margin-top: 1px;
  }

  .ov-warn-card.subtle {
    border-color: var(--ov-border);
    background: var(--ov-surface-sunk);
  }

  .ov-warn-card.subtle :global(.ov-warn-ico) {
    color: var(--info);
  }

  .ov-warn-body {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .ov-warn-body strong {
    font-size: 11.5px;
    font-weight: 650;
    color: var(--text);
  }

  .ov-warn-body p {
    margin: 0;
    font-size: 11px;
    line-height: 1.4;
    color: var(--text-2);
  }

  .ov-primary-cta {
    width: 100%;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 10px 14px;
    border-radius: 12px;
    border: 1px solid rgb(var(--accent-rgb) / 0.75);
    background: linear-gradient(
      180deg,
      rgb(var(--accent-rgb) / 0.34) 0%,
      rgb(var(--accent-rgb) / 0.20) 100%
    );
    box-shadow:
      0 1px 0 0 rgb(255 255 255 / 0.25) inset,
      0 8px 20px -8px rgb(var(--accent-rgb) / 0.5);
    color: var(--text);
    font-family: inherit;
    font-size: 12.5px;
    font-weight: 650;
    cursor: pointer;
    transition:
      background var(--dur-fast) var(--ease-out),
      transform var(--dur-fast) var(--ease-spring);
  }

  .ov-primary-cta:hover {
    background: linear-gradient(
      180deg,
      rgb(var(--accent-rgb) / 0.45) 0%,
      rgb(var(--accent-rgb) / 0.28) 100%
    );
  }

  .ov-primary-cta:active {
    transform: scale(0.975);
  }

  .ov-nav-hints {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 6px;
  }

  .ov-hint-item {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 10.5px;
    color: var(--text-2);
  }

  .ov-nav-hints kbd {
    min-width: 20px;
    padding: 2px 5px;
    font-size: 9.5px;
  }

  .ov-sys-grid {
    margin: 0;
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 7px 10px;
  }

  .ov-sys-grid dt {
    font-size: 9.5px;
    font-weight: 700;
    letter-spacing: 0.05em;
    text-transform: uppercase;
    color: var(--text-3);
  }

  .ov-sys-grid dd {
    margin: 1px 0 0;
    font-size: 11px;
    font-weight: 550;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
