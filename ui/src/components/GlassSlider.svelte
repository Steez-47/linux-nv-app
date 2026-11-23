<script lang="ts">
  interface Props {
    value: number
    min: number
    max: number
    step?: number
    unit?: string | null
    disabled?: boolean
    ariaLabel?: string
    formatValue?: (v: number) => string
    oninput?: (value: number) => void
    onchange?: (value: number) => void
  }

  let {
    value,
    min,
    max,
    step = 1,
    unit = null,
    disabled = false,
    ariaLabel = 'Slider',
    formatValue,
    oninput,
    onchange,
  }: Props = $props()

  let dragging = $state(false)
  let localValue = $state(0)

  $effect(() => {
    if (!dragging) {
      localValue = value
    }
  })

  const displayValue = $derived(dragging ? localValue : value)
  const pct = $derived(
    max > min ? Math.max(0, Math.min(100, ((displayValue - min) / (max - min)) * 100)) : 0,
  )
  const formatted = $derived(
    formatValue
      ? formatValue(displayValue)
      : `${displayValue}${unit ? (unit === '%' ? '%' : ` ${unit}`) : ''}`,
  )

  function handleInput(e: Event) {
    const v = Number((e.currentTarget as HTMLInputElement).value)
    localValue = v
    oninput?.(v)
  }

  function handleChange(e: Event) {
    const v = Number((e.currentTarget as HTMLInputElement).value)
    dragging = false
    localValue = v
    onchange?.(v)
  }
</script>

<!-- STZ 2.6.01 · Slider with glass lens drag thumb -->
<div class="nv-range" class:is-disabled={disabled} role="group">
  <input
    type="range"
    {min}
    {max}
    {step}
    {disabled}
    aria-label={ariaLabel}
    value={displayValue}
    style="--val: {pct}%"
    onpointerdown={() => (dragging = true)}
    onpointerup={() => (dragging = false)}
    oninput={handleInput}
    onchange={handleChange}
  />
  <output class="val-out mono">{formatted}</output>
</div>

<style>
  .nv-range {
    display: flex;
    align-items: center;
    gap: var(--s-3);
    min-width: 196px;
    max-width: 268px;
    width: 100%;
  }

  .nv-range.is-disabled {
    opacity: 0.4;
    pointer-events: none;
  }

  .nv-range input[type='range'] {
    flex: 1;
    min-width: 110px;
  }

  .val-out {
    min-width: 62px;
    text-align: right;
    font-size: var(--t-caption);
    font-weight: 600;
    color: var(--text-1);
    font-variant-numeric: tabular-nums;
    flex: none;
  }
</style>
