<script lang="ts">
  import OverlayIcon from './OverlayIcon.svelte'

  export interface ToastItem {
    id: number
    kind: 'error' | 'info' | 'success'
    message: string
  }

  let {
    toasts,
    onDismiss,
  }: {
    toasts: ToastItem[]
    onDismiss: (id: number) => void
  } = $props()
</script>

{#if toasts.length > 0}
  <div class="ov-toast-stack" role="status" aria-live="polite">
    {#each toasts as toast (toast.id)}
      <div class="toast ov-toast" data-kind={toast.kind}>
        <span
          class="ov-toast-ico"
          class:t-err={toast.kind === 'error'}
          class:t-ok={toast.kind === 'success'}
          class:t-info={toast.kind === 'info'}
        >
          {#if toast.kind === 'error'}
            <OverlayIcon name="alert-triangle" size={14} />
          {:else if toast.kind === 'success'}
            <OverlayIcon name="check" size={14} />
          {:else}
            <OverlayIcon name="info" size={14} />
          {/if}
        </span>
        <span class="ov-toast-msg">{toast.message}</span>
        <button
          type="button"
          class="icon-btn icon-btn--ghost icon-btn--sm pressable ov-toast-close ov-focusable"
          onclick={() => onDismiss(toast.id)}
          aria-label="Dismiss notification"
        >
          <OverlayIcon name="x" size={12} />
        </button>
      </div>
    {/each}
  </div>
{/if}

<style>
  .ov-toast-stack {
    position: absolute;
    left: 12px;
    right: 12px;
    bottom: 12px;
    display: grid;
    gap: 6px;
    z-index: 50;
    pointer-events: none;
  }

  .ov-toast {
    width: 100%;
    padding: 8px 8px 8px 12px;
    font-size: var(--t-caption);
  }

  .ov-toast-ico {
    display: inline-grid;
    place-items: center;
    flex-shrink: 0;
  }

  .ov-toast-msg {
    flex: 1;
    min-width: 0;
    line-height: 1.3;
  }

  .ov-toast-close {
    width: 24px;
    height: 24px;
    color: var(--text-3);
  }
</style>
