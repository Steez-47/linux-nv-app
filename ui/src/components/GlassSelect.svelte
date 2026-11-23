<script lang="ts" generics="T">
  import { Check, ChevronDown } from '@lucide/svelte'

  export interface DropdownOption<T> {
    value: T
    label: string
    description?: string
  }

  interface Props<T> {
    options: DropdownOption<T>[]
    value: T
    disabled?: boolean
    placeholder?: string
    ariaLabel?: string
    onchange?: (value: T) => void
  }

  let {
    options,
    value,
    disabled = false,
    placeholder = 'Select…',
    ariaLabel = 'Select option',
    onchange,
  }: Props<T> = $props()

  let open = $state(false)
  let rootEl = $state<HTMLDivElement | null>(null)
  const listboxId = `stz-sel-${Math.random().toString(36).slice(2, 9)}`

  const selectedOpt = $derived(
    options.find((o) => JSON.stringify(o.value) === JSON.stringify(value)) ?? null,
  )

  function selectOption(opt: DropdownOption<T>) {
    open = false
    if (JSON.stringify(opt.value) !== JSON.stringify(value)) {
      onchange?.(opt.value)
    }
  }

  $effect(() => {
    if (!open) return
    function onDocClick(e: PointerEvent) {
      if (rootEl && !rootEl.contains(e.target as Node)) {
        open = false
      }
    }
    function onKeyDown(e: KeyboardEvent) {
      if (e.key === 'Escape') open = false
    }
    window.addEventListener('pointerdown', onDocClick)
    window.addEventListener('keydown', onKeyDown)
    return () => {
      window.removeEventListener('pointerdown', onDocClick)
      window.removeEventListener('keydown', onKeyDown)
    }
  })
</script>

<!-- STZ 3.4.01 · Custom select with Steez popup listbox -->
<div bind:this={rootEl} class="select nv-select" class:is-open={open} class:is-disabled={disabled}>
  <button
    type="button"
    class="select-trigger"
    role="combobox"
    aria-controls={listboxId}
    aria-expanded={open}
    aria-label={ariaLabel}
    {disabled}
    onclick={() => (open = !open)}
  >
    <span class="value">{selectedOpt?.label ?? placeholder}</span>
    <span class="i-chev" aria-hidden="true">
      <ChevronDown size={15} />
    </span>
  </button>

  <div id={listboxId} class="popup sel-menu" class:open role="listbox">
    {#each options as opt, idx}
      {@const isSelected = JSON.stringify(opt.value) === JSON.stringify(value)}
      <button
        type="button"
        role="option"
        aria-selected={isSelected}
        class="option"
        style="--n: {idx}"
        onclick={() => selectOption(opt)}
      >
        <span class="opt-text">
          <span class="opt-label">{opt.label}</span>
          {#if opt.description}
            <span class="opt-desc">{opt.description}</span>
          {/if}
        </span>
        <span class="check-i" aria-hidden="true">
          <Check size={14} />
        </span>
      </button>
    {/each}
  </div>
</div>

<style>
  .nv-select {
    min-width: 196px;
    max-width: 268px;
    width: auto;
  }

  .nv-select.is-disabled {
    opacity: 0.45;
    pointer-events: none;
  }

  .nv-select .select-trigger {
    height: 36px;
    padding: 0 10px 0 12px;
    font-size: var(--t-callout);
    font-weight: 500;
  }

  .nv-select .value {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .nv-select .i-chev {
    display: inline-grid;
    place-items: center;
    flex: none;
  }

  .sel-menu {
    top: calc(100% + 6px);
    right: 0;
    left: auto;
    min-width: 100%;
    width: max-content;
    max-width: 310px;
    max-height: 290px;
    overflow-y: auto;
    --origin: top right;
  }

  .opt-text {
    display: grid;
    gap: 1px;
    min-width: 0;
  }

  .opt-label {
    font-size: var(--t-callout);
    font-weight: 500;
  }

  .opt-desc {
    font-size: 11px;
    color: var(--text-2);
    line-height: 1.3;
  }

  .option:hover .opt-desc,
  .option:focus-visible .opt-desc {
    color: inherit;
    opacity: 0.78;
  }

  .check-i {
    display: inline-grid;
    place-items: center;
    flex: none;
  }
</style>
