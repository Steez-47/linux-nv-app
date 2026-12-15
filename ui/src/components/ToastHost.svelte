<script lang="ts">
  import { AlertTriangle, CheckCircle2, Info, X, XCircle } from '@lucide/svelte'
  import { toasts } from '../lib/stores/toasts.svelte'
</script>

{#if toasts.items.length > 0}
  <div class="toasts" role="region" aria-label="Notifications" aria-live="polite">
    {#each toasts.items as item (item.id)}
      <div class="toast" role="status">
        <span
          class="t-ico"
          class:t-ok={item.kind === 'success'}
          class:t-err={item.kind === 'error'}
          class:t-warn={item.kind === 'warning'}
          class:t-info={item.kind === 'info'}
        >
          {#if item.kind === 'success'}
            <CheckCircle2 size={18} />
          {:else if item.kind === 'error'}
            <XCircle size={18} />
          {:else if item.kind === 'warning'}
            <AlertTriangle size={18} />
          {:else}
            <Info size={18} />
          {/if}
        </span>
        <span class="t-msg">{item.message}</span>
        <button
          type="button"
          class="icon-btn icon-btn--ghost icon-btn--sm t-close"
          aria-label="Dismiss"
          onclick={() => toasts.dismiss(item.id)}
        >
          <X size={14} />
        </button>
      </div>
    {/each}
  </div>
{/if}

<style>
  .toasts { position: fixed; z-index: 100; bottom: 18px; right: 20px; display: grid; gap: 8px; justify-items: end; max-width: min(420px, 92vw); }
  .toast { display: flex; align-items: center; gap: 10px; background: var(--popup); padding: 10px 12px 10px 14px; border-radius: 8px; border: 1px solid var(--edge); box-shadow: var(--shadow-3); }
  .t-ok { color: var(--success); }
  .t-err { color: var(--danger); }
  .t-info { color: var(--accent); }
  .t-ico {
    display: inline-grid;
    place-items: center;
    flex: none;
  }

  .t-warn {
    color: var(--warning);
  }

  .t-msg {
    color: var(--text-1);
    line-height: 1.45; overflow-wrap: anywhere;
  }

  .t-close {
    width: 24px;
    height: 24px;
    color: var(--text-3);
  }

  .t-close:hover {
    color: var(--text-1);
  }
</style>
