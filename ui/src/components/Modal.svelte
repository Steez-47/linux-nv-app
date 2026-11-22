<script lang="ts">
  import { X } from '@lucide/svelte'
  import type { Snippet } from 'svelte'

  interface Props {
    open: boolean
    title: string
    onclose: () => void
    children: Snippet
    actions?: Snippet
  }

  let { open, title, onclose, children, actions }: Props = $props()

  $effect(() => {
    if (!open) return
    function onKey(e: KeyboardEvent) {
      if (e.key === 'Escape') onclose()
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  })
</script>

{#if open}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="backdrop" onmousedown={(e) => { if (e.target === e.currentTarget) onclose() }}>
    <div class="dialog glass-card-strong" role="dialog" aria-modal="true" aria-label={title}>
      <header class="dialog-header">
        <h3>{title}</h3>
        <button type="button" class="btn btn-ghost btn-icon" aria-label="Close" onclick={onclose}>
          <X size={16} />
        </button>
      </header>

      <div class="dialog-body">
        {@render children()}
      </div>

      {#if actions}
        <footer class="dialog-actions">
          {@render actions()}
        </footer>
      {/if}
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 90;
    background: rgb(4 7 12 / 0.62);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 20px;
    animation: fadeIn var(--dur-fast) var(--ease-out) both;
  }

  :root[data-reduce-motion="true"] .backdrop,
  :root[data-reduce-motion="true"] .dialog {
    animation: none;
  }

  @keyframes fadeIn {
    from { opacity: 0; }
    to { opacity: 1; }
  }

  .dialog {
    width: 100%;
    max-width: 440px;
    background: var(--popover-bg);
    border-radius: var(--radius-lg);
    overflow: hidden;
    animation: dialogIn var(--dur-med) var(--ease-spring) both;
  }

  @keyframes dialogIn {
    from {
      opacity: 0;
      transform: translateY(10px) scale(0.96);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  .dialog-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 15px 18px;
    border-bottom: 1px solid var(--divider);
  }

  .dialog-header h3 {
    font-size: 15px;
    font-weight: 640;
  }

  .dialog-body {
    padding: 16px 18px;
    font-size: 13px;
    color: var(--text-2);
    line-height: 1.5;
  }

  .dialog-actions {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
    padding: 12px 18px;
    border-top: 1px solid var(--divider);
    background: var(--surface-subtle);
  }
</style>
