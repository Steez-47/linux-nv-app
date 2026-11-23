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

<!-- STZ 6.1.01 · Modal dialog -->
{#if open}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="nv-backdrop"
    onmousedown={(e) => {
      if (e.target === e.currentTarget) onclose()
    }}
  >
    <div class="dialog ov-card nv-dialog" role="dialog" aria-modal="true" aria-label={title}>
      <header class="dlg-head">
        <h2>{title}</h2>
        <button
          type="button"
          class="icon-btn icon-btn--ghost icon-btn--sm pressable"
          aria-label="Close"
          onclick={onclose}
        >
          <X size={16} />
        </button>
      </header>

      <div class="dlg-body">
        {@render children()}
      </div>

      {#if actions}
        <footer class="actions">
          {@render actions()}
        </footer>
      {/if}
    </div>
  </div>
{/if}

<style>
  .nv-backdrop {
    position: fixed;
    inset: 0;
    z-index: 90;
    background: hsl(var(--shade) / 0.42);
    -webkit-backdrop-filter: blur(6px);
    backdrop-filter: blur(6px);
    display: grid;
    place-items: center;
    padding: var(--s-5);
    animation: fadeIn var(--dur-2) var(--ease-out) both;
  }

  @keyframes fadeIn {
    from {
      opacity: 0;
    }
  }

  .nv-dialog {
    opacity: 1;
    transform: none;
    filter: none;
    animation: dlgIn var(--dur-3) var(--spring) both;
  }

  @keyframes dlgIn {
    from {
      opacity: 0;
      transform: scale(0.92) translateY(10px);
      filter: blur(6px);
    }
  }

  .dlg-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
    margin-bottom: var(--s-3);
  }

  .dlg-head h2 {
    margin: 0;
  }

  .dlg-body {
    font-size: var(--t-callout);
    color: var(--text-2);
    line-height: 1.5;
  }
</style>
