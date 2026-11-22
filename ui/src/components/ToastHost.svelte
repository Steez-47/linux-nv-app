<script lang="ts">
  import { AlertTriangle, CheckCircle2, Info, X, XCircle } from '@lucide/svelte'
  import { toasts } from '../lib/stores/toasts.svelte'
</script>

{#if toasts.items.length > 0}
  <div class="toast-host" role="region" aria-label="Notifications" aria-live="polite">
    {#each toasts.items as item (item.id)}
      <div class="toast {item.kind}">
        <span class="icon">
          {#if item.kind === 'success'}
            <CheckCircle2 size={16} />
          {:else if item.kind === 'error'}
            <XCircle size={16} />
          {:else if item.kind === 'warning'}
            <AlertTriangle size={16} />
          {:else}
            <Info size={16} />
          {/if}
        </span>
        <span class="msg">{item.message}</span>
        <button type="button" class="close" aria-label="Dismiss" onclick={() => toasts.dismiss(item.id)}>
          <X size={14} />
        </button>
      </div>
    {/each}
  </div>
{/if}

<style>
  .toast-host {
    position: fixed;
    right: 20px;
    bottom: 20px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    z-index: 100;
    pointer-events: none;
    max-width: 380px;
  }

  .toast {
    pointer-events: auto;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px 10px 13px;
    border-radius: var(--radius-md);
    background: var(--popover-bg);
    border: 1px solid var(--glass-border);
    box-shadow:
      0 1px 0 0 rgb(255 255 255 / 0.18) inset,
      0 18px 36px -12px rgb(0 0 0 / 0.52);
    backdrop-filter: blur(var(--glass-blur)) saturate(var(--glass-saturate));
    -webkit-backdrop-filter: blur(var(--glass-blur)) saturate(var(--glass-saturate));
    animation: toastIn var(--dur-med) var(--ease-spring) both;
  }

  :root[data-reduce-transparency="true"] .toast {
    backdrop-filter: none;
    -webkit-backdrop-filter: none;
  }

  :root[data-reduce-motion="true"] .toast {
    animation: none;
  }

  @keyframes toastIn {
    from {
      opacity: 0;
      transform: translateY(10px) scale(0.95);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  .icon {
    display: inline-flex;
    flex-shrink: 0;
  }

  .toast.success .icon { color: var(--success); }
  .toast.error .icon { color: var(--danger); }
  .toast.warning .icon { color: var(--warning); }
  .toast.info .icon { color: var(--info); }

  .msg {
    flex: 1;
    font-size: 12.5px;
    font-weight: 500;
    color: var(--text);
    line-height: 1.35;
  }

  .close {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    border-radius: 6px;
    border: none;
    background: transparent;
    color: var(--text-3);
    cursor: pointer;
    flex-shrink: 0;
    transition: background var(--dur-fast), color var(--dur-fast);
  }

  .close:hover {
    background: var(--surface-pill);
    color: var(--text);
  }
</style>
