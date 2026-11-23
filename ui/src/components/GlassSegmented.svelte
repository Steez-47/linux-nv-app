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
  let thumbEl = $state<HTMLSpanElement | null>(null)
  let btnEls = $state<(HTMLButtonElement | null)[]>([])
  let pillLeft = $state(0)
  let pillWidth = $state(0)
  let pillReady = $state(false)
  let prevLeft: number | null = null

  const activeIndex = $derived(
    options.findIndex((o) => JSON.stringify(o.value) === JSON.stringify(value)),
  )

  function updatePill(animate = true) {
    if (!containerEl || activeIndex < 0) {
      pillReady = false
      return
    }
    const btn = btnEls[activeIndex]
    if (!btn) return
    const pos = btn.offsetLeft
    const w = btn.offsetWidth
    pillLeft = pos
    pillWidth = w
    pillReady = true

    if (animate && prevLeft != null && prevLeft !== pos && thumbEl?.animate) {
      const reduced = document.documentElement.dataset.motion === 'reduced'
      if (!reduced) {
        const d = Math.min(Math.abs(pos - prevLeft) / (w || 1), 3)
        const s = 1 + Math.min(0.12 * d, 0.3)
        const k = 1 - Math.min(0.06 * d, 0.14)
        thumbEl.animate(
          [{ scale: '1 1' }, { scale: `${s} ${k}`, offset: 0.35 }, { scale: '1 1' }],
          { duration: 340, easing: 'ease-out' },
        )
      }
    }
    prevLeft = pos
  }

  $effect(() => {
    void activeIndex
    void options.length
    updatePill(pillReady)
    if (!containerEl) return
    const ro = new ResizeObserver(() => updatePill(false))
    ro.observe(containerEl)
    return () => ro.disconnect()
  })
</script>

<!-- STZ 2.4.01 · Segmented control with sliding liquid thumb -->
<div
  bind:this={containerEl}
  class="seg"
  class:seg--sm={size === 'sm'}
  class:is-disabled={disabled}
  role="radiogroup"
  aria-label={ariaLabel}
>
  {#if pillReady}
    <span
      bind:this={thumbEl}
      class="liquid-thumb"
      style="transform: translateX({pillLeft}px); width: {pillWidth}px"
      aria-hidden="true"
    ></span>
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
      onclick={() => {
        if (!disabled && !selected) onchange?.(opt.value)
      }}
    >
      {opt.label}
    </button>
  {/each}
</div>

<style>
  .seg--sm button {
    height: 28px;
    padding: 0 12px;
    font-size: var(--t-caption);
  }

  .is-disabled {
    opacity: 0.45;
    pointer-events: none;
  }
</style>
