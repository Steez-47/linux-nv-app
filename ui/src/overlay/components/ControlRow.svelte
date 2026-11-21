<script lang="ts">
  import type { Control, Json } from '../../lib/types'
  import OverlayIcon from './OverlayIcon.svelte'

  let {
    control,
    showInheritedBadge = false,
    busy = false,
    onChange,
    onReset,
  }: {
    control: Control
    showInheritedBadge?: boolean
    busy?: boolean
    onChange: (value: Json) => void
    onReset?: () => void
  } = $props()

  let effectiveValue = $derived(control.value === null ? control.default : control.value)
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
      pulseTimer = setTimeout(() => (pulse = false), 450)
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
      ) ?? control.kind.options[0] ?? null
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
  class:is-toggle={control.kind.type === 'toggle'}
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
          <span class="ov-badge lock" title="Requires administrator authorization">
            <OverlayIcon name="lock" size={10} />
          </span>
        {/if}

        {#if showInheritedBadge}
          {#if control.inherited}
            <span class="ov-badge inherited" title="Inherited from Global profile">Global</span>
          {:else}
            <span class="ov-badge override" title="Overridden for this game">Override</span>
            {#if onReset}
              <button
                type="button"
                class="ov-reset-mini ov-focusable"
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

      {#if control.description && control.available}
        <p class="ov-ctl-desc">{control.description}</p>
      {/if}
    </div>

    {#if control.kind.type === 'toggle'}
      <button
        type="button"
        role="switch"
        aria-checked={Boolean(effectiveValue)}
        aria-label={control.label}
        disabled={!control.available || busy}
        class="ov-switch ov-focusable"
        class:on={Boolean(effectiveValue)}
        onclick={() => commit(!Boolean(effectiveValue))}
      >
        <span class="ov-switch-thumb"></span>
      </button>
    {:else if control.kind.type === 'slider'}
      <div class="ov-val-bubble mono">
        {effectiveValue ?? control.kind.min}{#if control.kind.unit}<small>{control.kind.unit}</small>{/if}
      </div>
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
        class="ov-step-btn ov-focusable"
        disabled={!control.available || busy}
        onclick={() => stepSlider(-1)}
        aria-label="Decrease {control.label}"
      >
        <OverlayIcon name="minus" size={11} />
      </button>

      <div class="ov-slider-track-wrap">
        <div class="ov-slider-fill" style:width="{sliderPct}%"></div>
        <input
          type="range"
          min={kind.min}
          max={kind.max}
          step={kind.step}
          value={Number(effectiveValue ?? kind.min)}
          disabled={!control.available || busy}
          aria-label={control.label}
          class="ov-range"
          oninput={(e) => {
            const v = Number((e.currentTarget as HTMLInputElement).value)
            commit(v)
          }}
        />
      </div>

      <button
        type="button"
        class="ov-step-btn ov-focusable"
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
          class="ov-select-trigger ov-focusable"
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
            {#each kind.options as opt (JSON.stringify(opt.value))}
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
        class="ov-text-input ov-focusable"
        aria-label={control.label}
      />
      <button
        type="button"
        class="ov-apply-btn ov-focusable"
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
    border-radius: 12px;
    background: var(--ov-surface);
    border: 1px solid var(--ov-border);
    display: flex;
    flex-direction: column;
    gap: 7px;
    transition:
      background var(--dur-fast) var(--ease-out),
      border-color var(--dur-fast) var(--ease-out),
      transform var(--dur-fast) var(--ease-spring),
      box-shadow var(--dur-fast) var(--ease-out);
  }

  .ov-control-row:hover:not(.unavailable) {
    background: var(--ov-surface-hover);
    border-color: var(--ov-border-strong);
  }

  .ov-control-row.unavailable {
    opacity: 0.56;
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
    font-size: 12.5px;
    font-weight: 600;
    color: var(--text);
    text-shadow: var(--ov-text-shadow);
  }

  .ov-ctl-desc {
    margin: 2px 0 0;
    font-size: 10.5px;
    line-height: 1.35;
    color: var(--text-2);
  }

  .ov-badge {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    font-size: 9.5px;
    font-weight: 650;
    padding: 1px 5px;
    border-radius: 999px;
    border: 1px solid var(--ov-border);
  }

  .ov-badge.lock {
    color: var(--warning);
    background: rgb(255 181 71 / 0.14);
    border-color: rgb(255 181 71 / 0.35);
    padding: 2px 4px;
  }

  .ov-badge.inherited {
    color: var(--text-2);
    background: var(--ov-surface-sunk);
  }

  .ov-badge.override {
    color: var(--accent);
    background: rgb(var(--accent-rgb) / 0.16);
    border-color: rgb(var(--accent-rgb) / 0.45);
  }

  .ov-reset-mini {
    width: 18px;
    height: 18px;
    border-radius: 999px;
    border: 1px solid var(--ov-border);
    background: var(--ov-surface-sunk);
    color: var(--text-2);
    display: grid;
    place-items: center;
    cursor: pointer;
    padding: 0;
    transition:
      color var(--dur-fast) var(--ease-out),
      border-color var(--dur-fast) var(--ease-out),
      transform var(--dur-fast) var(--ease-spring);
  }

  .ov-reset-mini:hover {
    color: var(--text);
    border-color: rgb(var(--accent-rgb) / 0.6);
  }

  .ov-reset-mini:active {
    transform: rotate(-35deg) scale(0.9);
  }

  :global(.ov-busy-ico) {
    color: var(--accent);
  }

  /* Toggle switch */
  .ov-switch {
    position: relative;
    width: 38px;
    height: 22px;
    border-radius: 999px;
    border: 1px solid var(--ov-border-strong);
    background: var(--ov-surface-sunk);
    padding: 2px;
    cursor: pointer;
    flex-shrink: 0;
    transition:
      background var(--dur-fast) var(--ease-out),
      border-color var(--dur-fast) var(--ease-out),
      box-shadow var(--dur-fast) var(--ease-out),
      transform var(--dur-fast) var(--ease-spring);
  }

  .ov-switch:active:not(:disabled) {
    transform: scale(0.94);
  }

  .ov-switch.on {
    background: var(--accent);
    border-color: rgb(var(--accent-rgb) / 0.9);
    box-shadow: 0 0 12px rgb(var(--accent-rgb) / 0.42);
  }

  .ov-switch-thumb {
    display: block;
    width: 16px;
    height: 16px;
    border-radius: 999px;
    background: #fff;
    box-shadow: 0 1px 3px rgb(0 0 0 / 0.35);
    transition: transform var(--dur-med) var(--ease-spring);
  }

  .ov-switch.on .ov-switch-thumb {
    transform: translateX(16px);
  }

  /* Value bubble for slider */
  .ov-val-bubble {
    font-size: 11.5px;
    font-weight: 700;
    padding: 2px 7px;
    border-radius: 8px;
    background: rgb(var(--accent-rgb) / 0.16);
    border: 1px solid rgb(var(--accent-rgb) / 0.38);
    color: var(--text);
    white-space: nowrap;
    flex-shrink: 0;
  }

  .ov-control-row.unavailable .ov-val-bubble {
    background: var(--ov-surface-sunk);
    border-color: var(--ov-border);
    color: var(--text-2);
  }

  .ov-val-bubble small {
    margin-left: 2px;
    font-size: 10px;
    color: var(--text-2);
    font-weight: 500;
  }

  .mono {
    font-family: var(--font-mono);
  }

  /* Slider row */
  .ov-slider-row {
    display: flex;
    align-items: center;
    gap: 7px;
  }

  .ov-step-btn {
    width: 22px;
    height: 22px;
    border-radius: 7px;
    border: 1px solid var(--ov-border);
    background: var(--ov-surface-sunk);
    color: var(--text-2);
    display: grid;
    place-items: center;
    cursor: pointer;
    flex-shrink: 0;
    transition:
      background var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out),
      transform var(--dur-fast) var(--ease-spring);
  }

  .ov-step-btn:hover:not(:disabled) {
    background: var(--ov-surface-hover);
    color: var(--text);
  }

  .ov-step-btn:active:not(:disabled) {
    transform: scale(0.9);
  }

  .ov-slider-track-wrap {
    position: relative;
    flex: 1;
    height: 18px;
    display: flex;
    align-items: center;
  }

  .ov-slider-track-wrap::before {
    content: '';
    position: absolute;
    left: 0;
    right: 0;
    height: 5px;
    border-radius: 999px;
    background: var(--ov-track);
  }

  .ov-slider-fill {
    position: absolute;
    left: 0;
    height: 5px;
    border-radius: 999px;
    background: linear-gradient(90deg, rgb(var(--accent-rgb) / 0.75), var(--accent));
    box-shadow: 0 0 8px rgb(var(--accent-rgb) / 0.45);
    pointer-events: none;
  }

  .ov-range {
    position: relative;
    z-index: 1;
    width: 100%;
    margin: 0;
    appearance: none;
    -webkit-appearance: none;
    background: transparent;
    cursor: pointer;
    height: 18px;
  }

  .ov-range:focus {
    outline: none;
  }

  .ov-range::-webkit-slider-thumb {
    -webkit-appearance: none;
    width: 14px;
    height: 14px;
    border-radius: 999px;
    background: #fff;
    border: 2px solid var(--accent);
    box-shadow: 0 1px 4px rgb(0 0 0 / 0.45);
    transition: transform var(--dur-fast) var(--ease-spring);
  }

  .ov-range::-webkit-slider-thumb:hover {
    transform: scale(1.15);
  }

  .ov-range::-moz-range-thumb {
    width: 14px;
    height: 14px;
    border-radius: 999px;
    background: #fff;
    border: 2px solid var(--accent);
    box-shadow: 0 1px 4px rgb(0 0 0 / 0.45);
  }

  /* Segmented select */
  .ov-seg-group {
    display: flex;
    gap: 4px;
    padding: 3px;
    border-radius: 9px;
    background: var(--ov-surface-sunk);
    border: 1px solid var(--ov-border);
  }

  .ov-seg-btn {
    flex: 1;
    min-width: 0;
    padding: 5px 6px;
    border: 1px solid transparent;
    border-radius: 7px;
    background: transparent;
    color: var(--text-2);
    font-family: inherit;
    font-size: 11px;
    font-weight: 600;
    cursor: pointer;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    transition:
      background var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out),
      border-color var(--dur-fast) var(--ease-out);
  }

  .ov-seg-btn:hover:not(:disabled) {
    color: var(--text);
  }

  .ov-seg-btn.active {
    background: rgb(var(--accent-rgb) / 0.2);
    border-color: rgb(var(--accent-rgb) / 0.48);
    color: var(--text);
  }

  /* Dropdown select */
  .ov-select-wrap {
    position: relative;
  }

  .ov-select-trigger {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 6px 10px;
    border-radius: 9px;
    border: 1px solid var(--ov-border);
    background: var(--ov-surface-sunk);
    color: var(--text);
    font-family: inherit;
    font-size: 11.5px;
    font-weight: 550;
    cursor: pointer;
    transition: border-color var(--dur-fast) var(--ease-out);
  }

  .ov-select-trigger:hover:not(:disabled) {
    border-color: var(--ov-border-strong);
  }

  .ov-select-val {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .ov-select-chev {
    display: inline-flex;
    color: var(--text-2);
    transition: transform var(--dur-fast) var(--ease-out);
  }

  .ov-select-chev.open {
    transform: rotate(180deg);
  }

  .ov-select-menu {
    margin-top: 4px;
    padding: 4px;
    border-radius: 10px;
    background: var(--ov-panel-bg);
    border: 1px solid var(--ov-border-strong);
    box-shadow: 0 12px 30px rgb(0 0 0 / 0.45);
    display: flex;
    flex-direction: column;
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
    border-radius: 7px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--text);
    text-align: left;
    font-family: inherit;
    font-size: 11.5px;
    cursor: pointer;
  }

  .ov-select-opt:hover {
    background: var(--ov-surface-hover);
  }

  .ov-select-opt.active {
    background: rgb(var(--accent-rgb) / 0.16);
    border-color: rgb(var(--accent-rgb) / 0.4);
  }

  .ov-select-opt-text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .ov-select-opt-text small {
    font-size: 10px;
    color: var(--text-2);
  }

  :global(.ov-opt-check) {
    color: var(--accent);
    flex-shrink: 0;
  }

  /* Text input */
  .ov-text-row {
    display: flex;
    gap: 6px;
  }

  .ov-text-input {
    flex: 1;
    min-width: 0;
    padding: 6px 9px;
    border-radius: 8px;
    border: 1px solid var(--ov-border);
    background: var(--ov-surface-sunk);
    color: var(--text);
    font-family: var(--font-mono);
    font-size: 11px;
  }

  .ov-apply-btn {
    padding: 0 10px;
    border-radius: 8px;
    border: 1px solid rgb(var(--accent-rgb) / 0.5);
    background: rgb(var(--accent-rgb) / 0.2);
    color: var(--text);
    font-family: inherit;
    font-size: 11px;
    font-weight: 600;
    cursor: pointer;
  }

  .ov-unavailable-msg {
    display: flex;
    align-items: center;
    gap: 5px;
    font-size: 10.5px;
    color: var(--text-2);
    padding: 3px 6px;
    border-radius: 7px;
    background: var(--ov-surface-sunk);
  }
</style>
