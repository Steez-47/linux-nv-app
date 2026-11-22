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
      <div class="ov-toast" data-kind={toast.kind}>
        <span class="ov-toast-ico">
          {#if toast.kind === 'error'}
            <OverlayIcon name="alert-triangle" size={13} />
          {:else if toast.kind === 'success'}
            <OverlayIcon name="check" size={13} />
          {:else}
            <OverlayIcon name="info" size={13} />
          {/if}
        </span>
        <span class="ov-toast-msg">{toast.message}</span>
        <button
          type="button"
          class="ov-toast-close ov-focusable"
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
    display: flex;
    flex-direction: column;
    gap: 6px;
    z-index: 50;
    pointer-events: none;
  }

  .ov-toast {
    pointer-events: auto;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-radius: 11px;
    background: var(--ov-popover-bg);
    border: 1px solid var(--ov-border-strong);
    box-shadow: 0 10px 28px rgb(0 0 0 / 0.55);
    font-size: 11.5px;
    color: var(--text);
    animation: ov-toast-in var(--dur-fast) var(--ease-spring);
  }

  :root[data-reduce-motion='true'] .ov-toast {
    animation: none;
  }

  .ov-toast[data-kind='error'] {
    border-color: rgb(255 92 92 / 0.55);
  }

  .ov-toast[data-kind='error'] .ov-toast-ico {
    color: var(--danger);
  }

  .ov-toast[data-kind='success'] {
    border-color: rgb(87 214 141 / 0.5);
  }

  .ov-toast[data-kind='success'] .ov-toast-ico {
    color: var(--success);
  }

  .ov-toast[data-kind='info'] .ov-toast-ico {
    color: var(--info);
  }

  @keyframes ov-toast-in {
    from {
      opacity: 0;
      transform: translateY(8px) scale(0.96);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  .ov-toast-ico {
    display: inline-flex;
    flex-shrink: 0;
  }

  .ov-toast-msg {
    flex: 1;
    min-width: 0;
    line-height: 1.3;
  }

  .ov-toast-close {
    width: 22px;
    height: 22px;
    border-radius: 6px;
    border: none;
    background: transparent;
    color: var(--text-2);
    display: grid;
    place-items: center;
    cursor: pointer;
    flex-shrink: 0;
  }

  .ov-toast-close:hover {
    background: var(--ov-surface);
    color: var(--text);
  }
</style>
