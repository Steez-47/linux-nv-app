<script lang="ts">
  import { AlertTriangle, CheckCircle2, Info, X, XCircle } from '@lucide/svelte'
  import { toasts } from '../lib/stores/toasts.svelte'
</script>

<!-- STZ 5.1.01 · Bottom-center pill toasts -->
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
          class="icon-btn icon-btn--ghost icon-btn--sm pressable t-close"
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
    line-height: 1.3;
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
