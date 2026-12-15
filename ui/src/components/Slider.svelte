<script lang="ts">
  import { tick } from 'svelte'

  interface Props {
    value: number
    min: number
    max: number
    step?: number
    unit?: string | null
    disabled?: boolean
    ariaLabel: string
    formatValue?: (v: number) => string
    oninput?: (value: number) => void
    onchange: (value: number) => void
  }

  let { value, min, max, step = 1, unit = null, disabled = false, ariaLabel, formatValue, oninput, onchange }: Props = $props()
  let dragging = $state<number | null>(null)
  let editing = $state(false)
  let input = $state<HTMLInputElement>()
  let output = $state<HTMLButtonElement>()
  const display = $derived(dragging ?? value)
  const percentage = $derived(max <= min ? 0 : Math.max(0, Math.min(100, (display - min) / (max - min) * 100)))
  const text = $derived(formatValue?.(display) ?? `${display}${unit && unit !== '%' ? ' ' : ''}${unit ?? ''}`)

  async function edit() {
    editing = true
    await tick()
    input?.focus()
    input?.select()
  }

  async function finish(cancel = false, refocus = false) {
    if (!editing) return
    const raw = input?.valueAsNumber
    editing = false
    if (!cancel && raw != null && Number.isFinite(raw)) {
      const snapped = min + Math.round((raw - min) / step) * step
      const next = Math.max(min, Math.min(max, Number(snapped.toFixed(8))))
      if (next !== value) onchange(next)
    }
    if (refocus) {
      await tick()
      output?.focus()
    }
  }
</script>

<div class="range" role="group" aria-label={ariaLabel}>
  <input type="range" {min} {max} {step} {disabled}
    aria-label={ariaLabel} aria-valuetext={text} value={display} style:--val="{percentage}%"
    oninput={(event) => {
      dragging = event.currentTarget.valueAsNumber
      oninput?.(dragging)
    }}
    onpointercancel={() => (dragging = null)}
    onchange={(event) => {
      const next = event.currentTarget.valueAsNumber
      dragging = null
      if (value !== next) onchange(next)
    }} />
  {#if editing}
    <input type="number" bind:this={input} class="input mono" {min} {max} {step} {disabled} value={value}
      aria-label="Enter {ariaLabel}" onblur={() => finish()} onkeydown={(e) => {
        if (e.key === 'Escape' || e.key === 'Enter') {
          e.stopPropagation()
          e.preventDefault()
          void finish(e.key === 'Escape', true)
        }
      }} />
  {:else}
    <button class="mono" bind:this={output} {disabled} aria-label="Edit {ariaLabel} value, {text}"
      title="Enter a value from {min} to {max}{unit ? ` ${unit}` : ''}" onclick={edit}>{text}</button>
  {/if}
</div>

<style>
  .range { display: flex; align-items: center; gap: 11px; width: var(--range-width, 248px); max-width: 100%; }
  .range input[type='range'] { flex: 1; min-width: 70px; }
  .range .mono { flex: none; font-weight: 500; font-size: 12px; border: 1px solid var(--hairline); border-radius: 5px;
    background: var(--fill); width: 78px; height: 30px; padding: 0 4px; text-align: center; font-variant-numeric: tabular-nums; }
  button.mono:not(:disabled):hover { color: var(--accent); border-color: var(--accent-line); }
  input.mono:focus { border-color: var(--accent); }
  input[type=number] { appearance: textfield; }
  input[type=number]::-webkit-inner-spin-button { -webkit-appearance: none; }
</style>
