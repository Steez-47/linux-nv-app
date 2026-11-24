<script lang="ts">
  import { AlertTriangle, HelpCircle, Info, Lock, RotateCcw, Terminal } from '@lucide/svelte'
  import {
    CONTROL_GUIDES,
    DLSS_SCALE_PCT,
    enrichSelectOptions,
    formatControlValue,
    getControlSummary,
    isControlModified,
    resolveEffectiveValue,
  } from '../lib/controlCatalog'
  import type { Control, Json } from '../lib/types'
  import GlassSegmented from './GlassSegmented.svelte'
  import GlassSelect from './GlassSelect.svelte'
  import GlassSlider from './GlassSlider.svelte'
  import GlassToggle from './GlassToggle.svelte'

  interface Props {
    control: Control
    /** Render as a standalone glass card or a nested child inside a feature card */
    variant?: 'card' | 'nested'
    /** Per-game mode: show Global inheritance vs Custom override state */
    inheritable?: boolean
    /** Map of global control values to resolve real-backend `inherited && value === null` */
    inheritedValues?: Record<string, Json>
    /** Optional pending staged edits (GPU tuning) */
    pendingIds?: Set<string>
    pendingValues?: Record<string, Json>
    /** Visually soften when parent master switch is off */
    dimmed?: boolean
    /** Override availability when e.g. parent control is staged to enable this child */
    forceAvailable?: boolean
    onchange: (control: Control, value: Json) => void
    onresetInherit?: (control: Control) => void
  }

  let {
    control,
    variant = 'card',
    inheritable = false,
    inheritedValues,
    pendingIds,
    pendingValues,
    dimmed = false,
    forceAvailable = false,
    onchange,
    onresetInherit,
  }: Props = $props()

  let guideOpen = $state(false)
  let textDraft = $state<string | null>(null)

  const guide = $derived(CONTROL_GUIDES[control.id])
  const summary = $derived(getControlSummary(control))
  const effectiveVal = $derived(resolveEffectiveValue(control, inheritedValues, pendingValues))
  const globalVal = $derived(
    inheritedValues && control.id in inheritedValues ? inheritedValues[control.id] : control.default,
  )
  const isAvailable = $derived(control.available || forceAvailable)
  const isPending = $derived(pendingIds?.has(control.id) ?? false)
  const isModified = $derived(isControlModified(control, effectiveVal))
  const isCustomOverride = $derived(inheritable && isAvailable && !control.inherited)
  const enrichedOptions = $derived(enrichSelectOptions(control))

  const hasDeepGuide = $derived(
    Boolean(guide?.whatItDoes || guide?.whenToUse || guide?.caveat || guide?.mechanism),
  )

  const scalePreview = $derived.by(() => {
    if (control.id === 'dlss.sr.mode' && typeof effectiveVal === 'string') {
      return DLSS_SCALE_PCT[effectiveVal] ?? null
    }
    if (control.id === 'dlss.sr.scale' && isAvailable) {
      const pct = Number(effectiveVal ?? control.default ?? 67)
      return { pct, note: `${pct}% custom render scale` }
    }
    return null
  })

  function shouldUseSegmented(c: Control): boolean {
    if (c.kind.type !== 'select') return false
    const opts = c.kind.options
    if (opts.length < 2 || opts.length > 3) return false
    const totalChars = opts.reduce((acc, o) => acc + o.label.length, 0)
    const anyDesc = enrichedOptions.some((o) => Boolean(o.description))
    return !anyDesc && totalChars <= 30
  }

  function sliderFormatter(c: Control): ((v: number) => string) | undefined {
    if (c.kind.type !== 'slider') return undefined
    const unit = c.kind.unit
    if (
      c.id === 'perf.fpsLimit' ||
      c.id === 'gpu.lockedClocks' ||
      c.id === 'nv.shaderCacheSize' ||
      c.id === 'dlss.fg.dynamicTarget'
    ) {
      return (v: number) => {
        if (v === 0) {
          if (c.id === 'perf.fpsLimit') return 'Unlimited'
          if (c.id === 'gpu.lockedClocks') return 'Unlocked'
          return 'Auto'
        }
        return unit ? (unit === '%' ? `${v}%` : `${v} ${unit}`) : String(v)
      }
    }
    return undefined
  }

  function commitText() {
    if (textDraft === null) return
    const current = String(effectiveVal ?? '')
    if (textDraft !== current) {
      onchange(control, textDraft)
    }
    textDraft = null
  }
</script>

<div
  class="ci"
  class:ci--card={variant === 'card'}
  class:ci--nested={variant === 'nested'}
  class:glass={variant === 'card'}
  class:is-unavail={!isAvailable}
  class:is-dimmed={dimmed && isAvailable}
  class:is-pending={isPending}
  class:is-override={isCustomOverride}
  class:is-modified={!inheritable && isModified && isAvailable}
>
  <div class="ci-main">
    <div class="ci-info">
      <div class="ci-head">
        <span class="ci-title">{control.label}</span>

        {#if isPending}
          <span class="badge tone-info ci-badge">Pending</span>
        {/if}

        {#if control.requiresPrivilege}
          <span class="badge tone-warn ci-badge" title="Requires administrator authorization (pkexec)">
            <Lock size={10} />
            <span>Admin</span>
          </span>
        {/if}

        {#if guide?.risk === 'caution'}
          <span class="badge tone-warn ci-badge" title="Adjust gradually and monitor stability or temperatures">
            <AlertTriangle size={10} />
            <span>Caution</span>
          </span>
        {/if}

        {#if inheritable && isAvailable}
          {#if control.inherited}
            <span class="ci-origin mono" title="Inheriting from your Global Profile">
              Global · {formatControlValue(control, globalVal)}
            </span>
          {:else}
            <span class="badge tone-info ci-badge">Custom</span>
            {#if onresetInherit}
              <button
                type="button"
                class="ci-reset pressable"
                title="Reset to Global ({formatControlValue(control, globalVal)})"
                onclick={() => onresetInherit?.(control)}
              >
                <RotateCcw size={11} />
                <span>Use Global</span>
              </button>
            {/if}
          {/if}
        {/if}

        {#if hasDeepGuide}
          <button
            type="button"
            class="ci-help pressable"
            class:is-open={guideOpen}
            aria-expanded={guideOpen}
            aria-label="Explain {control.label}"
            title="What does this do?"
            onclick={() => (guideOpen = !guideOpen)}
          >
            <HelpCircle size={13} />
            <span>{guideOpen ? 'Hide guide' : 'Explain'}</span>
          </button>
        {/if}
      </div>

      {#if summary}
        <p class="ci-summary">{summary}</p>
      {/if}

      {#if scalePreview}
        <div class="scale-preview">
          <div class="scale-track" aria-hidden="true">
            <span class="scale-fill" style="width: {scalePreview.pct}%"></span>
          </div>
          <span class="scale-lbl mono">{scalePreview.note}</span>
        </div>
      {/if}

      {#if !isAvailable && control.unavailableReason}
        <p class="ci-unavail">
          <Info size={12} />
          <span>{control.unavailableReason}</span>
        </p>
      {/if}
    </div>

    <div class="ci-widget">
      {#if control.kind.type === 'toggle'}
        <GlassToggle
          checked={Boolean(effectiveVal)}
          disabled={!isAvailable}
          ariaLabel={control.label}
          onchange={(v) => onchange(control, v)}
        />
      {:else if control.kind.type === 'slider'}
        <GlassSlider
          value={Number(effectiveVal ?? control.default ?? control.kind.min)}
          min={control.kind.min}
          max={control.kind.max}
          step={control.kind.step}
          unit={control.kind.unit}
          disabled={!isAvailable}
          ariaLabel={control.label}
          formatValue={sliderFormatter(control)}
          onchange={(v) => onchange(control, v)}
        />
      {:else if control.kind.type === 'select'}
        {#if shouldUseSegmented(control)}
          <GlassSegmented
            options={enrichedOptions}
            value={effectiveVal}
            disabled={!isAvailable}
            size="sm"
            ariaLabel={control.label}
            onchange={(v) => onchange(control, v)}
          />
        {:else}
          <GlassSelect
            options={enrichedOptions}
            value={effectiveVal}
            disabled={!isAvailable}
            ariaLabel={control.label}
            onchange={(v) => onchange(control, v)}
          />
        {/if}
      {:else if control.kind.type === 'text'}
        <input
          type="text"
          class="input input--plain text-ctrl mono"
          placeholder={control.kind.placeholder ?? ''}
          disabled={!isAvailable}
          aria-label={control.label}
          value={textDraft ?? String(effectiveVal ?? '')}
          oninput={(e) => {
            textDraft = (e.currentTarget as HTMLInputElement).value
          }}
          onblur={commitText}
          onkeydown={(e) => {
            if (e.key === 'Enter') {
              commitText()
              ;(e.currentTarget as HTMLInputElement).blur()
            }
          }}
        />
      {/if}
    </div>
  </div>

  {#if guideOpen && guide}
    <div class="ci-guide">
      <div class="guide-grid">
        <div class="guide-block">
          <span class="guide-k">What it does</span>
          <p>{guide.whatItDoes}</p>
        </div>
        <div class="guide-block">
          <span class="guide-k">When to use it</span>
          <p>{guide.whenToUse}</p>
        </div>
      </div>

      {#if guide.caveat}
        <div class="guide-caveat">
          <AlertTriangle size={13} />
          <span>{guide.caveat}</span>
        </div>
      {/if}

      <div class="guide-foot">
        {#if guide.mechanism}
          <span class="guide-mech mono selectable">
            <Terminal size={11} />
            <span>{guide.mechanism}</span>
          </span>
        {/if}
        {#if guide.tags && guide.tags.length > 0}
          <div class="guide-tags">
            {#each guide.tags as tag}
              <span class="badge ci-badge">{tag}</span>
            {/each}
          </div>
        {/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .ci {
    position: relative;
    z-index: 1;
    transition:
      opacity var(--dur-1) var(--ease-out),
      background-color var(--dur-1) var(--ease-out),
      box-shadow var(--dur-1) var(--ease-out);
  }

  .ci:has(:global(.nv-select.is-open)),
  .ci:focus-within {
    z-index: 30;
  }

  .ci--card {
    padding: var(--s-4) var(--s-5);
    border-radius: var(--r-lg);
  }

  .ci--card.is-override,
  .ci--card.is-pending {
    box-shadow:
      var(--shadow-2),
      inset 0 0 0 var(--stroke-w) var(--accent-line);
  }

  .ci--nested {
    padding: var(--s-3) var(--s-4);
    border-top: var(--stroke-w) solid var(--hairline);
  }

  .ci--nested:first-child {
    border-top: none;
  }

  .ci--nested.is-pending {
    background: var(--accent-soft);
  }

  .ci.is-unavail {
    opacity: 0.56;
  }

  .ci.is-dimmed {
    opacity: 0.62;
  }

  .ci-main {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-4);
  }

  .ci-info {
    flex: 1;
    min-width: 0;
    display: grid;
    gap: 5px;
  }

  .ci-head {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
  }

  .ci-title {
    font-size: var(--t-callout);
    font-weight: 600;
    color: var(--text-1);
  }

  .ci-badge {
    height: 20px;
    padding: 0 7px;
    font-size: 10.5px;
  }

  .ci-origin {
    display: inline-flex;
    align-items: center;
    height: 20px;
    padding: 0 8px;
    border-radius: var(--r-full);
    background: var(--fill);
    color: var(--text-3);
    font-size: 10.5px;
    font-weight: 500;
  }

  .ci-reset {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 20px;
    padding: 0 8px;
    border-radius: var(--r-full);
    background: var(--fill);
    color: var(--text-2);
    font-size: 10.5px;
    font-weight: 600;
  }

  .ci-reset:hover {
    background: var(--fill-2);
    color: var(--text-1);
  }

  .ci-help {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 20px;
    padding: 0 7px;
    border-radius: var(--r-full);
    color: var(--text-3);
    font-size: 11px;
    font-weight: 500;
  }

  .ci-help:hover,
  .ci-help.is-open {
    background: var(--fill-2);
    color: var(--text-1);
  }

  .ci-summary {
    font-size: var(--t-caption);
    color: var(--text-2);
    line-height: 1.45;
    max-width: 56ch;
  }

  .scale-preview {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 2px;
    max-width: 280px;
  }

  .scale-track {
    flex: 1;
    height: 4px;
    border-radius: 99px;
    background: var(--fill-2);
    overflow: hidden;
  }

  .scale-fill {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--accent);
    transition: width var(--dur-2) var(--ease-out);
  }

  .scale-lbl {
    font-size: 10.5px;
    color: var(--text-3);
    white-space: nowrap;
  }

  .ci-unavail {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 11.5px;
    color: var(--warning);
    margin-top: 2px;
  }

  .ci-widget {
    flex: none;
    display: flex;
    align-items: center;
    justify-content: flex-end;
  }

  .text-ctrl {
    width: 236px;
    height: 36px;
    font-size: var(--t-caption);
    padding: 0 12px;
  }

  /* Inline expandable guide drawer */
  .ci-guide {
    margin-top: var(--s-3);
    padding: var(--s-3) var(--s-4);
    border-radius: var(--r-md);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
    display: grid;
    gap: var(--s-3);
    animation: pageRise var(--dur-1) var(--ease-out) both;
  }

  .guide-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--s-4);
  }

  .guide-block {
    display: grid;
    gap: 3px;
    align-content: start;
  }

  .guide-k {
    font-size: 10.5px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-3);
  }

  .guide-block p {
    font-size: var(--t-caption);
    color: var(--text-2);
    line-height: 1.5;
  }

  .guide-caveat {
    display: flex;
    align-items: flex-start;
    gap: 7px;
    padding: 8px 10px;
    border-radius: var(--r-sm);
    background: var(--warning-soft);
    color: var(--warning);
    font-size: var(--t-caption);
    line-height: 1.4;
  }

  .guide-caveat :global(svg) {
    flex: none;
    margin-top: 2px;
  }

  .guide-foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
    flex-wrap: wrap;
    padding-top: var(--s-2);
    border-top: var(--stroke-w) solid var(--hairline);
  }

  .guide-mech {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    color: var(--text-3);
    word-break: break-all;
  }

  .guide-tags {
    display: flex;
    align-items: center;
    gap: 5px;
    flex-wrap: wrap;
  }

  @media (max-width: 760px) {
    .ci-main {
      flex-direction: column;
      align-items: stretch;
      gap: var(--s-3);
    }

    .ci-widget {
      justify-content: flex-start;
    }

    .guide-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
