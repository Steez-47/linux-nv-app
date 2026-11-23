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
        return 'XDG GlobalShortcuts'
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
  <section class="ov-info-card">
    <div class="ov-card-head">
      <span class="ov-card-title">
        <OverlayIcon name="keyboard" size={14} />
        <span>Overlay hotkey</span>
      </span>
      <span class="badge ov-mini-b">{backendLabel}</span>
    </div>

    <div class="ov-hotkey-row">
      <div class="ov-kbd-group">
        {#each hotkeyParts as part, i (part + i)}
          {#if i > 0}<span class="faint">+</span>{/if}
          <kbd>{part}</kbd>
        {/each}
      </div>
      <span class="caption">Toggle HUD anytime</span>
    </div>

    <div class="ov-cmd-row">
      <code class="ov-cmd mono">{status?.toggleCommand ?? 'nv-control --toggle-overlay'}</code>
      <button
        type="button"
        class="icon-btn icon-btn--ghost icon-btn--sm pressable ov-copy-btn ov-focusable"
        onclick={copyCommand}
        title="Copy CLI toggle command"
        aria-label="Copy CLI toggle command"
      >
        <OverlayIcon name={copied ? 'check' : 'copy'} size={13} />
      </button>
    </div>
  </section>

  {#if status?.warning}
    <div class="banner tone-warn ov-banner">
      <OverlayIcon name="alert-triangle" size={14} class="ov-b-ico" />
      <div>
        <strong>Compositor notice</strong>
        <p>{status.warning}</p>
      </div>
    </div>
  {:else if systemInfo?.sessionType === 'wayland'}
    <div class="banner tone-info ov-banner">
      <OverlayIcon name="info" size={14} class="ov-b-ico" />
      <div>
        <strong>Wayland session</strong>
        <p>Overlay renders over borderless &amp; windowed games. Exclusive fullscreen or Gamescope may cover it.</p>
      </div>
    </div>
  {/if}

  <button
    type="button"
    class="btn btn--filled btn--block pressable ov-focusable"
    onclick={onOpenMain}
  >
    <OverlayIcon name="external-link" size={15} />
    <span>Open NV Control</span>
  </button>

  <section class="ov-info-card">
    <span class="ov-card-title">Controls &amp; navigation</span>
    <div class="ov-nav-hints">
      <div class="ov-hint-item"><kbd>↑</kbd><kbd>↓</kbd><span>Move focus</span></div>
      <div class="ov-hint-item"><kbd>←</kbd><kbd>→</kbd><span>Adjust / cycle</span></div>
      <div class="ov-hint-item"><kbd>Q</kbd><kbd>E</kbd><span>Switch tabs</span></div>
      <div class="ov-hint-item"><kbd>Esc</kbd><span>Hide overlay</span></div>
    </div>
  </section>

  <section class="ov-info-card">
    <span class="ov-card-title">System</span>
    <dl class="kv ov-kv">
      <dt>GPU</dt>
      <dd>{gpu?.name.replace('NVIDIA GeForce ', '') ?? '—'}</dd>
      <dt>Driver</dt>
      <dd class="mono">{systemInfo?.driverVersion ?? gpu?.driverVersion ?? '—'}</dd>
      <dt>Session</dt>
      <dd>{systemInfo?.sessionType ?? '—'}{systemInfo?.desktop ? ` · ${systemInfo.desktop}` : ''}</dd>
      <dt>Distro</dt>
      <dd>{systemInfo?.distro ?? '—'}</dd>
    </dl>
  </section>
</div>

<style>
  .ov-tab-pane {
    display: grid;
    gap: 8px;
  }

  .ov-info-card {
    padding: 10px 12px;
    border-radius: var(--r-md);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
    display: grid;
    gap: 8px;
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
    font-size: var(--t-caption);
    font-weight: 600;
    color: var(--text-1);
  }

  .ov-mini-b {
    height: 20px;
    padding: 0 7px;
    font-size: 10px;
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

  .ov-cmd-row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 4px 4px 9px;
    border-radius: var(--r-sm);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
  }

  .ov-cmd {
    flex: 1;
    min-width: 0;
    font-size: 11px;
    color: var(--text-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .ov-copy-btn {
    width: 24px;
    height: 24px;
  }

  .ov-banner {
    padding: 8px 10px;
    gap: 8px;
  }

  .ov-banner strong {
    font-size: 11.5px;
  }

  .ov-banner p {
    font-size: 11px;
    line-height: 1.35;
  }

  .ov-banner :global(.ov-b-ico) {
    color: var(--tone);
    flex-shrink: 0;
    margin-top: 2px;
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
    font-size: 11px;
    color: var(--text-2);
  }

  .ov-kv {
    font-size: 11.5px;
    gap: 6px var(--s-4);
  }

  .ov-kv dd {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
