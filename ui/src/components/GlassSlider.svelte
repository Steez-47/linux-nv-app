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
  let hovered = $state(false)
  let localValue = $state(0)

  $effect(() => {
    if (!dragging) {
      localValue = value
    }
  })

  const displayValue = $derived(dragging ? localValue : value)
  const pct = $derived(max > min ? Math.max(0, Math.min(100, ((displayValue - min) / (max - min)) * 100)) : 0)
  const formatted = $derived(
    formatValue ? formatValue(displayValue) : `${displayValue}${unit ? (unit === '%' ? '%' : ` ${unit}`) : ''}`,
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

<div
  class="glass-slider"
  class:disabled
  class:active={dragging || hovered}
  onmouseenter={() => (hovered = true)}
  onmouseleave={() => (hovered = false)}
  role="group"
>
  <div class="track-wrap">
    <div class="track-bg">
      <div class="track-fill" style="width: {pct}%"></div>
    </div>

    <div class="thumb-visual" class:dragging style="left: {pct}%">
      <div class="bubble" class:visible={dragging}>
        <span class="mono">{formatted}</span>
      </div>
    </div>

    <input
      type="range"
      {min}
      {max}
      {step}
      {disabled}
      aria-label={ariaLabel}
      value={displayValue}
      onpointerdown={() => (dragging = true)}
      onpointerup={() => (dragging = false)}
      oninput={handleInput}
      onchange={handleChange}
    />
  </div>

  <span class="readout mono">{formatted}</span>
</div>

<style>
  .glass-slider {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 190px;
    max-width: 270px;
    width: 100%;
  }

  .glass-slider.disabled {
    opacity: 0.42;
    pointer-events: none;
  }

  .track-wrap {
    position: relative;
    flex: 1;
    height: 28px;
    display: flex;
    align-items: center;
  }

  .track-bg {
    position: relative;
    width: 100%;
    height: 6px;
    border-radius: 999px;
    background: var(--surface-input);
    border: 1px solid var(--divider);
    overflow: hidden;
  }

  .track-fill {
    height: 100%;
    border-radius: 999px;
    background: linear-gradient(90deg, rgb(var(--accent-rgb) / 0.72), var(--accent));
    box-shadow: 0 0 14px rgb(var(--accent-rgb) / 0.75);
  }

  .thumb-visual {
    position: absolute;
    top: 50%;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    transform: translate(-50%, -50%);
    background: linear-gradient(180deg, #ffffff 0%, #e4eaf3 100%);
    border: 1px solid rgb(255 255 255 / 0.9);
    box-shadow:
      0 2px 8px rgb(0 0 0 / 0.42),
      0 0 0 2px rgb(var(--accent-rgb) / 0.25);
    pointer-events: none;
    transition:
      transform var(--dur-fast) var(--ease-spring),
      box-shadow var(--dur-fast) var(--ease-out);
  }

  .glass-slider.active .thumb-visual {
    box-shadow:
      0 2px 10px rgb(0 0 0 / 0.45),
      0 0 0 4px rgb(var(--accent-rgb) / 0.28);
  }

  .thumb-visual.dragging {
    transform: translate(-50%, -50%) scale(1.16);
  }

  .bubble {
    position: absolute;
    bottom: calc(100% + 9px);
    left: 50%;
    transform: translateX(-50%) translateY(4px) scale(0.92);
    padding: 3px 8px;
    border-radius: var(--radius-xs);
    background: var(--popover-bg);
    border: 1px solid var(--glass-border);
    box-shadow: var(--glass-shadow);
    backdrop-filter: blur(16px);
    color: var(--text);
    font-size: 11px;
    font-weight: 600;
    white-space: nowrap;
    opacity: 0;
    pointer-events: none;
    transition:
      opacity var(--dur-fast) var(--ease-out),
      transform var(--dur-fast) var(--ease-spring);
  }

  .bubble.visible {
    opacity: 1;
    transform: translateX(-50%) translateY(0) scale(1);
  }

  input[type='range'] {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    margin: 0;
    opacity: 0;
    cursor: pointer;
  }

  .readout {
    min-width: 62px;
    text-align: right;
    font-size: 12px;
    font-weight: 560;
    color: var(--text);
    padding: 3px 8px;
    border-radius: var(--radius-xs);
    background: var(--surface-pill);
    border: 1px solid var(--divider);
  }
</style>
