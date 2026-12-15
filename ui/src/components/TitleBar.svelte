<script lang="ts">
  import { Minus, PanelLeft, PanelsTopLeft, Square, X } from '@lucide/svelte'
  import { api, errorMessage, win } from '../lib/api'
  import { sections } from '../lib/navigation'
  import { app } from '../lib/stores/app.svelte'
  import { toasts } from '../lib/stores/toasts.svelte'

  let { compact, toggleSidebar }: { compact: boolean; toggleSidebar: () => void } = $props()
  let toggling = $state(false)
  const label = $derived(sections.find((s) => s.id === app.route.page)?.label)
  const overlayAction = $derived(app.overlayStatus?.visible ? 'Hide overlay' : 'Show overlay')

  async function toggleOverlay() {
    toggling = true
    try {
      app.overlayStatus = await api.overlayToggle()
    } catch (e) {
      toasts.error(errorMessage(e))
    } finally {
      toggling = false
    }
  }
</script>

<header data-tauri-drag-region>
  <button class="icon-btn icon-btn--sm" aria-label="Toggle sidebar" aria-expanded={!compact}
    title="Toggle sidebar (Ctrl+B)" onclick={toggleSidebar}>
    <PanelLeft size={16} />
  </button>
  <span class="section" data-tauri-drag-region>{label}</span>
  <button class="quick-overlay" disabled={toggling} onclick={toggleOverlay} aria-label={overlayAction}>
    <PanelsTopLeft size={15} />
    {overlayAction}
    <kbd>{app.settings.overlayHotkey}</kbd>
  </button>
  <div class="windows">
    <button aria-label="Minimize" title="Minimize" onclick={() => win.minimize()}><Minus size={15} /></button>
    <button aria-label="Maximize or restore" title="Maximize or restore" onclick={() => win.toggleMaximize()}><Square size={11} /></button>
    <button aria-label="Close" title="Close" class="close" onclick={() => win.close()}><X size={15} /></button>
  </div>
</header>

<style>
  header, .quick-overlay, .windows { display: flex; align-items: center; }
  header { padding-left: calc(var(--gutter) - 7px); gap: 12px; border-bottom: 1px solid var(--hairline); }
  .section { font-weight: 570; color: var(--text-2); letter-spacing: -.01em; }
  .quick-overlay {
    margin-left: auto;
    color: var(--text-2);
    font-size: 12px;
    font-weight: 500;
    gap: 8px;
    padding: 5px 8px;
    border-radius: 5px;
  }
  .quick-overlay:hover { color: var(--text-1); background: var(--fill); }
  .windows { gap: 2px; padding-right: 9px; }
  .windows::before { content: ''; height: 18px; border-left: 1px solid var(--hairline); margin-right: 8px; }
  .windows button { width: 34px; height: 32px; border-radius: 5px; color: var(--text-2); display: grid; place-items: center; }
  .windows button:hover { color: var(--text-1); background: var(--fill-2); }
  .windows .close:hover { background: #c42d3f; color: white; }
</style>
