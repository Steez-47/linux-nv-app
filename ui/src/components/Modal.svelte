<script lang="ts">
  import { X } from '@lucide/svelte'
  import type { Snippet } from 'svelte'

  interface Props {
    open: boolean
    title: string
    onclose: () => void
    children: Snippet
    actions?: Snippet
    wide?: boolean
    busy?: boolean
  }

  let { open, title, onclose, children, actions, wide = false, busy = false }: Props = $props()
  let dialog = $state<HTMLDialogElement>()
  const id = $props.id()

  $effect(() => {
    if (open && dialog) {
      const element = dialog
      element.showModal()
      return () => element.close()
    }
  })
</script>

{#if open}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <dialog bind:this={dialog} aria-labelledby={id} class:wide
    oncancel={(e) => { e.preventDefault(); if (!busy) onclose() }}
    onmousedown={(e) => {
      if (e.target !== dialog || busy) return
      const box = e.currentTarget.getBoundingClientRect()
      if (e.clientX < box.left || e.clientX > box.right || e.clientY < box.top || e.clientY > box.bottom) onclose()
    }}>
    <header>
      <h2 {id}>{title}</h2>
      <button class="icon-btn icon-btn--sm" aria-label="Close {title}" disabled={busy} onclick={onclose}><X size={17} /></button>
    </header>
    <div class="body">{@render children()}</div>
    {#if actions}
      <footer>{@render actions()}</footer>
    {/if}
  </dialog>
{/if}

<style>
  dialog {
    width: min(510px, calc(100vw - 48px));
    max-height: calc(100vh - 64px);
    border: 1px solid var(--edge);
    box-shadow: var(--shadow-4);
    border-radius: 12px;
    padding: 0;
    background: var(--bg);
    color: var(--text-1);
  }
  dialog[open] { display: flex; flex-direction: column; animation: appear .13s ease-out; }
  dialog.wide { width: min(790px, calc(100vw - 60px)); height: min(568px, calc(100vh - 54px)); }
  dialog::backdrop { background: rgb(3 6 12 / .54); }
  header, footer { display: flex; align-items: center; gap: 8px; flex-shrink: 0; }
  header { justify-content: space-between; padding: 14px 16px 14px 22px; border-bottom: 1px solid var(--hairline); }
  footer { padding: 15px 20px; justify-content: flex-end; border-top: 1px solid var(--hairline); }
  .body { overflow-y: auto; padding: 20px 22px; font-size: 13px; }
  .wide .body { padding: 0; flex: 1; min-height: 0; }
  @keyframes appear { from { opacity: .4; transform: translateY(3px); } }
</style>
