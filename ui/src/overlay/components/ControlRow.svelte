<script lang="ts">
  import { enrichSelectOptions, getControlSummary } from '../../lib/controlCatalog'
  import type { Control, Json } from '../../lib/types'
  import OverlayIcon from './OverlayIcon.svelte'

  let {
    control,
    inheritedValue,
    showInheritedBadge = false,
    busy = false,
    onChange,
    onReset,
  }: {
    control: Control
    inheritedValue?: Json
    showInheritedBadge?: boolean
    busy?: boolean
    onChange: (value: Json) => void
    onReset?: () => void
  } = $props()

  let effectiveValue = $derived(
    control.value !== null && control.value !== undefined
      ? control.value
      : inheritedValue !== undefined && inheritedValue !== null
        ? inheritedValue
        : control.default,
  )
  let summaryText = $derived(getControlSummary(control))
  let enrichedOptions = $derived(enrichSelectOptions(control))
  let pulse = $state(false)
  let dropdownOpen = $state(false)
  let textDraft = $state('')
  let pulseTimer: ReturnType<typeof setTimeout> | undefined

  $effect(() => {
    if (control.kind.type === 'text') {
      textDraft = effectiveValue == null ? '' : String(effectiveValue)
    }
  })

  function triggerPulse() {
    pulse = false
    clearTimeout(pulseTimer)
    queueMicrotask(() => {
      pulse = true
      pulseTimer = setTimeout(() => (pulse = false), 420)
    })
  }

  function commit(val: Json) {
    if (!control.available || busy) return
    triggerPulse()
    onChange(val)
  }

  function stepSlider(dir: -1 | 1) {
    if (control.kind.type !== 'slider') return
    const { min, max, step } = control.kind
    const cur = typeof effectiveValue === 'number' ? effectiveValue : Number(effectiveValue ?? min)
    const next = Math.max(min, Math.min(max, Math.round((cur + dir * step) * 1000) / 1000))
    if (next !== cur) commit(next)
  }

  function cycleSelect(dir: -1 | 1) {
    if (control.kind.type !== 'select') return
    const opts = control.kind.options
    if (opts.length === 0) return
    const idx = opts.findIndex((o) => JSON.stringify(o.value) === JSON.stringify(effectiveValue))
    const nextIdx = idx < 0 ? 0 : (idx + dir + opts.length) % opts.length
    commit(opts[nextIdx].value)
  }

  function handleRowKeyDown(e: KeyboardEvent) {
    if (!control.available) return
    if (e.target instanceof HTMLInputElement && e.target.type === 'text') {
      if (e.key === 'Enter') {
        e.preventDefault()
        commit(textDraft)
      }
      return
    }

    if (e.key === 'ArrowLeft') {
      if (control.kind.type === 'slider') {
        e.preventDefault()
        stepSlider(-1)
      } else if (control.kind.type === 'select') {
        e.preventDefault()
        cycleSelect(-1)
      } else if (control.kind.type === 'toggle') {
        e.preventDefault()
        commit(false)
      }
    } else if (e.key === 'ArrowRight') {
      if (control.kind.type === 'slider') {
        e.preventDefault()
        stepSlider(1)
      } else if (control.kind.type === 'select') {
        e.preventDefault()
        cycleSelect(1)
      } else if (control.kind.type === 'toggle') {
        e.preventDefault()
        commit(true)
      }
    } else if (e.key === 'Enter' || e.key === ' ') {
      if (e.target instanceof HTMLButtonElement) return
      if (control.kind.type === 'toggle') {
        e.preventDefault()
        commit(!Boolean(effectiveValue))
      } else if (control.kind.type === 'select') {
        e.preventDefault()
        dropdownOpen = !dropdownOpen
      }
    } else if (e.key === 'Escape' && dropdownOpen) {
      e.stopPropagation()
      dropdownOpen = false
    }
  }

  let selectedOption = $derived.by(() => {
    if (control.kind.type !== 'select') return null
    return (
      control.kind.options.find(
        (o) => JSON.stringify(o.value) === JSON.stringify(effectiveValue),
      ) ??
      control.kind.options[0] ??
      null
    )
  })

  let useSegmentedSelect = $derived.by(() => {
    if (control.kind.type !== 'select') return false
    const opts = control.kind.options
    return opts.length <= 3 && opts.every((o) => o.label.length <= 13)
  })

  let sliderPct = $derived.by(() => {
    if (control.kind.type !== 'slider') return 0
    const { min, max } = control.kind
    const num = typeof effectiveValue === 'number' ? effectiveValue : min
    if (max <= min) return 0
    return Math.max(0, Math.min(100, ((num - min) / (max - min)) * 100))
  })
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div
  class="ov-control-row"
  class:unavailable={!control.available}
  class:ov-value-pulse={pulse}
  role="group"
  aria-label={control.label}
  data-nav-item="true"
  tabindex="0"
  onkeydown={handleRowKeyDown}
>
  <div class="ov-ctl-head">
    <div class="ov-ctl-labels">
      <div class="ov-ctl-title-line">
        <span class="ov-ctl-label">{control.label}</span>

        {#if control.requiresPrivilege}
          <span class="badge tone-warn ov-mini-b" title="Requires administrator authorization">
            <OverlayIcon name="lock" size={10} />
          </span>
        {/if}

        {#if showInheritedBadge}
          {#if control.inherited}
            <span class="badge ov-mini-b" title="Inherited from Global profile">Global</span>
          {:else}
            <span class="badge tone-info ov-mini-b" title="Overridden for this game">Override</span>
            {#if onReset}
              <button
                type="button"
                class="ov-reset-mini pressable ov-focusable"
                onclick={(e) => {
                  e.stopPropagation()
                  triggerPulse()
                  onReset()
                }}
                title="Reset to Global default"
                aria-label="Reset {control.label} to Global"
              >
                <OverlayIcon name="rotate-ccw" size={10} />
              </button>
            {/if}
          {/if}
        {/if}

        {#if busy}
          <OverlayIcon name="loader" size={12} class="ov-spin ov-busy-ico" />
        {/if}
      </div>

      {#if summaryText && control.available}
        <p class="ov-ctl-desc">{summaryText}</p>
      {/if}
    </div>

    {#if control.kind.type === 'toggle'}
      <button
        type="button"
        role="switch"
        aria-checked={Boolean(effectiveValue)}
        aria-label={control.label}
        disabled={!control.available || busy}
        class="switch ov-sw ov-focusable"
        onclick={() => commit(!Boolean(effectiveValue))}
      >
        <span class="knob"></span>
      </button>
    {:else if control.kind.type === 'slider'}
      <span class="ov-val-out mono">
        {effectiveValue ?? control.kind.min}{#if control.kind.unit}<small>{control.kind.unit}</small>{/if}
      </span>
    {/if}
  </div>

  {#if !control.available && control.unavailableReason}
    <div class="ov-unavailable-msg">
      <OverlayIcon name="slashed-circle" size={11} />
      <span>{control.unavailableReason}</span>
    </div>
  {:else if control.kind.type === 'slider'}
    {@const kind = control.kind}
    <div class="ov-slider-row">
      <button
        type="button"
        class="ov-step-btn pressable ov-focusable"
        disabled={!control.available || busy}
        onclick={() => stepSlider(-1)}
        aria-label="Decrease {control.label}"
      >
        <OverlayIcon name="minus" size={11} />
      </button>

      <input
        type="range"
        min={kind.min}
        max={kind.max}
        step={kind.step}
        value={Number(effectiveValue ?? kind.min)}
        disabled={!control.available || busy}
        aria-label={control.label}
        class="ov-range"
        style="--val: {sliderPct}%"
        oninput={(e) => {
          const v = Number((e.currentTarget as HTMLInputElement).value)
          commit(v)
        }}
      />

      <button
        type="button"
        class="ov-step-btn pressable ov-focusable"
        disabled={!control.available || busy}
        onclick={() => stepSlider(1)}
        aria-label="Increase {control.label}"
      >
        <OverlayIcon name="plus" size={11} />
      </button>
    </div>
  {:else if control.kind.type === 'select'}
    {@const kind = control.kind}
    {#if useSegmentedSelect}
      <div class="ov-seg-group" role="radiogroup" aria-label={control.label}>
        {#each kind.options as opt (JSON.stringify(opt.value))}
          {@const active = JSON.stringify(opt.value) === JSON.stringify(effectiveValue)}
          <button
            type="button"
            role="radio"
            aria-checked={active}
            disabled={!control.available || busy}
            class="ov-seg-btn ov-focusable"
            class:active
            onclick={() => commit(opt.value)}
            title={opt.description}
          >
            {opt.label}
          </button>
        {/each}
      </div>
    {:else}
      <div class="ov-select-wrap">
        <button
          type="button"
          class="select-trigger ov-sel-trig ov-focusable"
          disabled={!control.available || busy}
          aria-expanded={dropdownOpen}
          onclick={() => (dropdownOpen = !dropdownOpen)}
        >
          <span class="ov-select-val">{selectedOption?.label ?? String(effectiveValue)}</span>
          <span class="ov-select-chev" class:open={dropdownOpen}>
            <OverlayIcon name="chevron-down" size={13} />
          </span>
        </button>

        {#if dropdownOpen}
          <div class="ov-select-menu" role="listbox">
            {#each enrichedOptions as opt (JSON.stringify(opt.value))}
              {@const active = JSON.stringify(opt.value) === JSON.stringify(effectiveValue)}
              <button
                type="button"
                role="option"
                aria-selected={active}
                class="ov-select-opt ov-focusable"
                class:active
                onclick={() => {
                  dropdownOpen = false
                  commit(opt.value)
                }}
              >
                <div class="ov-select-opt-text">
                  <span>{opt.label}</span>
                  {#if opt.description}
                    <small>{opt.description}</small>
                  {/if}
                </div>
                {#if active}
                  <OverlayIcon name="check" size={13} class="ov-opt-check" />
                {/if}
              </button>
            {/each}
          </div>
        {/if}
      </div>
    {/if}
  {:else if control.kind.type === 'text'}
    <div class="ov-text-row">
      <input
        type="text"
        bind:value={textDraft}
        placeholder={control.kind.placeholder ?? ''}
        disabled={!control.available || busy}
        class="input input--plain ov-text-input mono ov-focusable"
        aria-label={control.label}
      />
      <button
        type="button"
        class="btn btn--tinted btn--sm pressable ov-focusable"
        disabled={!control.available || busy}
        onclick={() => commit(textDraft)}
      >
        Apply
      </button>
    </div>
  {/if}
</div>

<style>
  .ov-control-row {
    padding: 9px 10px;
    border-radius: var(--r-md);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
    display: grid;
    gap: 7px;
    transition: background-color var(--dur-1) var(--ease-out);
  }

  .ov-control-row:hover:not(.unavailable) {
    background: var(--fill-2);
  }

  .ov-control-row.unavailable {
    opacity: 0.55;
  }

  .ov-ctl-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .ov-ctl-labels {
    flex: 1;
    min-width: 0;
  }

  .ov-ctl-title-line {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 5px;
  }

  .ov-ctl-label {
    font-size: var(--t-caption);
    font-weight: 600;
    color: var(--text-1);
  }

  .ov-ctl-desc {
    margin: 2px 0 0;
    font-size: 11px;
    line-height: 1.35;
    color: var(--text-2);
  }

  .ov-mini-b {
    height: 18px;
    padding: 0 6px;
    font-size: 10px;
  }

  .ov-reset-mini {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: var(--fill-2);
    color: var(--text-2);
    display: grid;
    place-items: center;
  }

  .ov-reset-mini:hover {
    color: var(--text-1);
  }

  :global(.ov-busy-ico) {
    color: var(--accent-text);
  }

  /* Compact Steez switch */
  .ov-sw {
    width: 40px;
    height: 24px;
  }

  .ov-sw .knob {
    width: 20px;
    height: 20px;
  }

  .ov-sw[aria-checked='true'] .knob {
    transform: translateX(16px);
  }

  .ov-sw:active .knob {
    width: 24px;
  }

  .ov-sw[aria-checked='true']:active .knob {
    transform: translateX(12px);
  }

  .ov-val-out {
    font-size: var(--t-caption);
    font-weight: 600;
    color: var(--text-1);
    white-space: nowrap;
  }

  .ov-val-out small {
    margin-left: 2px;
    font-size: 10px;
    color: var(--text-2);
    font-weight: 400;
  }

  .ov-unavailable-msg {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 11px;
    color: var(--warning);
  }

  .ov-slider-row {
    display: flex;
    align-items: center;
    gap: 7px;
  }

  .ov-step-btn {
    width: 22px;
    height: 22px;
    border-radius: var(--r-xs);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
    color: var(--text-2);
    display: grid;
    place-items: center;
    flex-shrink: 0;
  }

  .ov-step-btn:hover:not(:disabled) {
    background: var(--fill-2);
    color: var(--text-1);
  }

  .ov-range {
    flex: 1;
    height: 20px;
  }

  .ov-range::-webkit-slider-thumb {
    width: 16px;
    height: 16px;
    margin-top: -5px;
  }

  .ov-range::-moz-range-thumb {
    width: 16px;
    height: 16px;
  }

  .ov-seg-group {
    display: flex;
    gap: 2px;
    padding: 3px;
    border-radius: var(--r-sm);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
  }

  .ov-seg-btn {
    flex: 1;
    min-width: 0;
    height: 26px;
    padding: 0 6px;
    border-radius: calc(var(--r-sm) - 3px);
    color: var(--text-2);
    font-size: 11px;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    transition: background-color var(--dur-1) var(--ease-out), color var(--dur-1) var(--ease-out);
  }

  .ov-seg-btn:hover:not(:disabled) {
    color: var(--text-1);
  }

  .ov-seg-btn.active {
    background: var(--thumb);
    color: var(--text-1);
    box-shadow: var(--shadow-1), inset 0 0 0 var(--stroke-w) var(--glass-rim);
  }

  .ov-select-wrap {
    position: relative;
  }

  .ov-sel-trig {
    height: 32px;
    padding: 0 10px;
    font-size: var(--t-caption);
    font-weight: 500;
    justify-content: space-between;
  }

  .ov-select-val {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .ov-select-chev {
    display: inline-flex;
    color: var(--text-2);
    transition: transform var(--dur-2) var(--spring);
  }

  .ov-select-chev.open {
    transform: rotate(180deg);
  }

  .ov-select-menu {
    margin-top: 4px;
    padding: 4px;
    border-radius: var(--r-md);
    background: var(--glass-thick);
    box-shadow: var(--shadow-3), inset 0 0 0 var(--stroke-w) var(--glass-rim);
    display: grid;
    gap: 2px;
    max-height: 180px;
    overflow-y: auto;
  }

  .ov-select-opt {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 6px 8px;
    border-radius: var(--r-sm);
    color: var(--text-1);
    text-align: left;
    font-size: var(--t-caption);
    transition: background-color var(--dur-1) var(--ease-out);
  }

  .ov-select-opt:hover {
    background: var(--accent);
    color: var(--accent-ink);
  }

  .ov-select-opt.active {
    background: var(--accent-soft);
    color: var(--accent-text);
  }

  .ov-select-opt-text {
    display: grid;
    min-width: 0;
  }

  .ov-select-opt-text small {
    font-size: 10px;
    opacity: 0.78;
  }

  :global(.ov-opt-check) {
    flex-shrink: 0;
  }

  .ov-text-row {
    display: flex;
    gap: 6px;
  }

  .ov-text-input {
    flex: 1;
    min-width: 0;
    height: 32px;
    padding: 0 10px;
    font-size: 11px;
  }
</style>
