<script lang="ts" generics="T">
  export interface SegmentOption<T> {
    value: T
    label: string
    description?: string
  }

  interface Props<T> {
    options: SegmentOption<T>[]
    value: T
    disabled?: boolean
    size?: 'sm' | 'md'
    ariaLabel?: string
    onchange?: (value: T) => void
  }

  let {
    options,
    value,
    disabled = false,
    size = 'md',
    ariaLabel = 'Options',
    onchange,
  }: Props<T> = $props()

  let containerEl = $state<HTMLDivElement | null>(null)
  let btnEls = $state<(HTMLButtonElement | null)[]>([])
  let pillLeft = $state(0)
  let pillWidth = $state(0)
  let pillReady = $state(false)

  const activeIndex = $derived(
    options.findIndex((o) => JSON.stringify(o.value) === JSON.stringify(value)),
  )

  function updatePill() {
    if (!containerEl || activeIndex < 0) {
      pillReady = false
      return
    }
    const btn = btnEls[activeIndex]
    if (!btn) return
    pillLeft = btn.offsetLeft
    pillWidth = btn.offsetWidth
    pillReady = true
  }

  $effect(() => {
    void activeIndex
    void options.length
    updatePill()
    if (!containerEl) return
    const ro = new ResizeObserver(() => updatePill())
    ro.observe(containerEl)
    return () => ro.disconnect()
  })
</script>

<div
  bind:this={containerEl}
  class="segmented"
  class:sm={size === 'sm'}
  class:disabled
  role="radiogroup"
  aria-label={ariaLabel}
>
  {#if pillReady}
    <div
      class="pill"
      style="transform: translateX({pillLeft}px); width: {pillWidth}px"
      aria-hidden="true"
    ></div>
  {/if}

  {#each options as opt, idx}
    {@const selected = idx === activeIndex}
    <button
      bind:this={btnEls[idx]}
      type="button"
      role="radio"
      aria-checked={selected}
      {disabled}
      title={opt.description ?? opt.label}
      class="seg-btn"
      class:selected
      onclick={() => {
        if (!disabled && !selected) onchange?.(opt.value)
      }}
    >
      {opt.label}
    </button>
  {/each}
</div>

<style>
  .segmented {
    position: relative;
    display: inline-flex;
    align-items: center;
    padding: 3px;
    border-radius: var(--radius-sm);
    background: var(--surface-input);
    border: 1px solid var(--glass-border);
    box-shadow: 0 2px 6px -2px rgb(0 0 0 / 0.25) inset;
    max-width: 100%;
  }

  .segmented.disabled {
    opacity: 0.45;
    pointer-events: none;
  }

  .pill {
    position: absolute;
    top: 3px;
    bottom: 3px;
    left: 0;
    border-radius: calc(var(--radius-sm) - 3px);
    background: var(--glass-bg-strong);
    border: 1px solid var(--glass-highlight);
    box-shadow:
      0 1px 0 0 rgb(255 255 255 / 0.22) inset,
      0 4px 12px -4px rgb(0 0 0 / 0.35);
    pointer-events: none;
    transition:
      transform var(--dur-med) var(--ease-spring),
      width var(--dur-med) var(--ease-spring);
  }

  :root[data-theme="light"] .pill {
    background: rgb(255 255 255 / 0.92);
    box-shadow:
      0 1px 0 0 #ffffff inset,
      0 2px 8px -2px rgb(15 23 42 / 0.16);
  }

  .seg-btn {
    position: relative;
    z-index: 1;
    border: none;
    background: transparent;
    color: var(--text-2);
    font-family: inherit;
    font-size: 12.5px;
    font-weight: 550;
    padding: 5px 12px;
    border-radius: calc(var(--radius-sm) - 3px);
    cursor: pointer;
    white-space: nowrap;
    transition: color var(--dur-fast) var(--ease-out);
  }

  .segmented.sm .seg-btn {
    font-size: 12px;
    padding: 4px 10px;
  }

  .seg-btn:hover:not(:disabled) {
    color: var(--text);
  }

  .seg-btn.selected {
    color: var(--text);
    font-weight: 600;
  }
</style>
