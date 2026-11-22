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
  const listboxId = `gs-${Math.random().toString(36).slice(2, 9)}`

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
    function onDocClick(e: MouseEvent) {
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

<div bind:this={rootEl} class="glass-select" class:open class:disabled>
  <button
    type="button"
    class="trigger"
    role="combobox"
    aria-controls={listboxId}
    aria-expanded={open}
    aria-label={ariaLabel}
    {disabled}
    onclick={() => (open = !open)}
  >
    <span class="trigger-label">{selectedOpt?.label ?? placeholder}</span>
    <span class="chevron" class:rotated={open}>
      <ChevronDown size={15} />
    </span>
  </button>

  {#if open}
    <div id={listboxId} class="menu" role="listbox">
      {#each options as opt}
        {@const isSelected = JSON.stringify(opt.value) === JSON.stringify(value)}
        <button
          type="button"
          role="option"
          aria-selected={isSelected}
          class="option"
          class:selected={isSelected}
          onclick={() => selectOption(opt)}
        >
          <div class="option-text">
            <span class="option-label">{opt.label}</span>
            {#if opt.description}
              <span class="option-desc">{opt.description}</span>
            {/if}
          </div>
          {#if isSelected}
            <span class="check-icon">
              <Check size={14} />
            </span>
          {/if}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .glass-select {
    position: relative;
    min-width: 196px;
    max-width: 260px;
  }

  .glass-select.disabled {
    opacity: 0.45;
    pointer-events: none;
  }

  .trigger {
    width: 100%;
    height: 34px;
    padding: 0 11px 0 12px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--glass-border);
    background: var(--glass-bg-strong);
    color: var(--text);
    font-family: inherit;
    font-size: 12.5px;
    font-weight: 550;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    cursor: pointer;
    box-shadow: 0 1px 0 0 rgb(255 255 255 / 0.14) inset;
    transition:
      border-color var(--dur-fast) var(--ease-out),
      background var(--dur-fast) var(--ease-out),
      box-shadow var(--dur-fast) var(--ease-out);
  }

  .trigger:hover:not(:disabled) {
    background: var(--glass-bg-hover);
    border-color: var(--glass-highlight);
  }

  .glass-select.open .trigger {
    border-color: rgb(var(--accent-rgb) / 0.65);
    box-shadow: 0 0 0 3px rgb(var(--accent-rgb) / 0.16);
  }

  .trigger-label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    text-align: left;
  }

  .chevron {
    display: inline-flex;
    color: var(--text-2);
    transition: transform var(--dur-fast) var(--ease-out);
    flex-shrink: 0;
  }

  .chevron.rotated {
    transform: rotate(180deg);
  }

  .menu {
    position: absolute;
    top: calc(100% + 6px);
    right: 0;
    min-width: 100%;
    width: max-content;
    max-width: 310px;
    max-height: 290px;
    overflow-y: auto;
    padding: 5px;
    border-radius: var(--radius-md);
    background: var(--popover-bg);
    border: 1px solid var(--glass-border);
    box-shadow:
      0 1px 0 0 rgb(255 255 255 / 0.2) inset,
      0 22px 48px -12px rgb(0 0 0 / 0.55);
    backdrop-filter: blur(var(--glass-blur)) saturate(var(--glass-saturate));
    -webkit-backdrop-filter: blur(var(--glass-blur)) saturate(var(--glass-saturate));
    z-index: 60;
    animation: dropIn var(--dur-fast) var(--ease-out) both;
  }

  :root[data-reduce-transparency="true"] .menu {
    backdrop-filter: none;
    -webkit-backdrop-filter: none;
  }

  :root[data-reduce-motion="true"] .menu {
    animation: none;
  }

  @keyframes dropIn {
    from {
      opacity: 0;
      transform: translateY(-4px) scale(0.98);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  .option {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 7px 10px;
    border-radius: var(--radius-xs);
    border: none;
    background: transparent;
    color: var(--text);
    font-family: inherit;
    text-align: left;
    cursor: pointer;
    transition: background var(--dur-fast) var(--ease-out);
  }

  .option:hover {
    background: var(--glass-bg-hover);
  }

  .option.selected {
    background: rgb(var(--accent-rgb) / 0.14);
  }

  .option-text {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
  }

  .option-label {
    font-size: 12.5px;
    font-weight: 560;
    color: var(--text);
  }

  .option-desc {
    font-size: 11px;
    color: var(--text-2);
    line-height: 1.3;
  }

  .check-icon {
    display: inline-flex;
    color: var(--accent);
    flex-shrink: 0;
  }
</style>
