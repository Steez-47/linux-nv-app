<script lang="ts">
  import { AlertTriangle, CircleHelp, Lock, RotateCcw, Terminal } from '@lucide/svelte'
  import {
    CONTROL_GUIDES, DLSS_SCALE_PCT, enrichSelectOptions, formatControlValue,
    getControlSummary, resolveEffectiveValue,
  } from '../lib/controlCatalog'
  import type { Control, Json } from '../lib/types'
  import Segmented from './Segmented.svelte'
  import Select from './Select.svelte'
  import Slider from './Slider.svelte'
  import Toggle from './Toggle.svelte'

  interface Props {
    control: Control
    inheritable: boolean
    inheritedValues?: Record<string, Json>
    pendingValues?: Record<string, Json>
    forceAvailable?: boolean
    onchange: (control: Control, value: Json) => void
    onresetInherit?: (control: Control) => void
  }

  let {
    control, inheritable, inheritedValues, pendingValues,
    forceAvailable = false, onchange, onresetInherit,
  }: Props = $props()

  let guideOpen = $state(false)
  let draft = $state<string | null>(null)
  const guide = $derived(CONTROL_GUIDES[control.id])
  const available = $derived(control.available || forceAvailable)
  const pending = $derived(pendingValues && control.id in pendingValues)
  const effective = $derived(resolveEffectiveValue(control, inheritedValues, pendingValues))
  const global = $derived(inheritedValues?.[control.id] ?? control.default)
  const options = $derived(enrichSelectOptions(control))
  const segmented = $derived(control.id === 'gpu.fanMode' || (
    options.length >= 2 && options.length <= 3 && !options.some((o) => o.description)
    && options.reduce((sum, o) => sum + o.label.length, 0) <= 28
  ))
  const scale = $derived(control.id === 'dlss.sr.mode' && typeof effective === 'string'
    ? DLSS_SCALE_PCT[effective]?.note : undefined)

  function commitText() {
    if (draft !== null && draft !== String(effective ?? '')) onchange(control, draft)
    draft = null
  }
</script>

<div class="setting" class:unavailable={!available} class:pending>
  <div class="line">
    <div class="info">
      <div class="heading">
        <strong>{control.label}</strong>
        {#if guide}
          <button type="button" class="help" aria-expanded={guideOpen} aria-label="Explain {control.label}"
            title="About {control.label}" onclick={() => (guideOpen = !guideOpen)}>
            <CircleHelp size={14} />
          </button>
        {/if}
        {#if control.requiresPrivilege && available}
          <span class="lock" title="Requires administrator authorization" role="img" aria-label="Requires administrator authorization">
            <Lock size={12} />
          </span>
        {/if}
        {#if guide?.risk === 'caution' && available}
          <span class="risk" title={guide.caveat ?? 'Adjust gradually and monitor stability'} role="img" aria-label="Use caution">
            <AlertTriangle size={13} />
          </span>
        {/if}
        {#if pending}<span class="change">Staged</span>{/if}
      </div>
      {#if !available}
        <p>{control.unavailableReason ?? 'Unavailable on this system'}</p>
      {:else if control.id === 'gpu.fanMode' && effective === 'manual'}
        <p class="risk">Manual speed disables automatic cooling. Monitor the GPU temperature under load.</p>
      {:else if getControlSummary(control)}
        <p>{getControlSummary(control)}{#if scale} <span class="change">{scale}</span>{/if}</p>
      {/if}
    </div>

    {#if inheritable}
      {#if control.inherited}
        <span class="origin" title="Inherited from the global profile">{available ? 'Global' : ''}</span>
      {:else if onresetInherit}
        <button class="reset" title="Use global value ({formatControlValue(control, global)})"
          aria-label="Use global value for {control.label}" onclick={() => onresetInherit?.(control)}>
          <RotateCcw size={12} />Use global
        </button>
      {/if}
    {/if}

    <div class="widget">
      {#if control.kind.type === 'toggle'}
        <Toggle checked={Boolean(effective)} disabled={!available} ariaLabel={control.label}
          onchange={(v) => onchange(control, v)} />
      {:else if control.kind.type === 'slider'}
        <Slider value={Number(effective ?? control.default ?? control.kind.min)}
          min={control.kind.min} max={control.kind.max} step={control.kind.step} unit={control.kind.unit}
          disabled={!available} ariaLabel={control.label}
          formatValue={(v) => formatControlValue(control, v)}
          onchange={(v) => onchange(control, v)} />
      {:else if control.kind.type === 'select'}
        {#if segmented}
          <Segmented {options} value={effective} size="sm" disabled={!available} ariaLabel={control.label}
            onchange={(v) => onchange(control, v)} />
        {:else}
          <Select {options} value={effective} disabled={!available} ariaLabel={control.label}
            onchange={(v) => onchange(control, v)} />
        {/if}
      {:else}
        <input type="text" class="input mono" aria-label={control.label}
          placeholder={control.kind.placeholder ?? ''} disabled={!available}
          value={draft ?? String(effective ?? '')} oninput={(e) => (draft = e.currentTarget.value)}
          onblur={commitText} onkeydown={(e) => {
            if (e.key === 'Escape') {
              draft = null
              e.currentTarget.value = String(effective ?? '')
            }
            if (e.key === 'Enter' || e.key === 'Escape') e.currentTarget.blur()
          }} />
      {/if}
    </div>
  </div>

  {#if guideOpen && guide}
    <div class="guide selectable">
      <p>{guide.whatItDoes}</p>
      <p>{guide.whenToUse}</p>
      {#if guide.caveat}
        <p class="risk"><AlertTriangle size={14} />{guide.caveat}</p>
      {/if}
      {#if guide.mechanism}
        <p class="mechanism"><Terminal size={14} /><code>{guide.mechanism}</code></p>
      {/if}
    </div>
  {/if}
</div>

<style>
  :global(.setting) + .setting { border-top: 1px solid var(--hairline); }
  .line { display: flex; align-items: center; gap: 18px; min-height: 65px; padding: 13px 0; }
  .info { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  .heading { display: flex; gap: 8px; align-items: center; flex-wrap: wrap; }
  strong { font-size: 13.5px; letter-spacing: -.007em; font-weight: 550; }
  .unavailable strong { color: var(--text-2); }
  .help, .lock { color: var(--text-3); }
  .help { display: grid; place-items: center; width: 22px; height: 22px; margin: -1px -4px; border-radius: 50%; }
  .help:hover, .help[aria-expanded="true"] { color: var(--accent); background: var(--accent-soft); }
  .risk { color: var(--warning); }
  .change, .pending strong { color: var(--accent); }
  .change { font-size: 11.5px; }
  .reset, .origin { font-size: 11.5px; font-weight: 490; color: var(--text-3); }
  .reset { display: flex; align-items: center; gap: 5px; color: var(--accent); padding-block: 6px; }
  .reset:hover { text-decoration: underline; }
  p { color: var(--text-2); font-size: 12px; line-height: 1.5; margin-top: 3px; max-width: 78ch; }
  .unavailable p { color: var(--text-3); }
  .widget { display: flex; justify-content: flex-end; align-items: center; flex: none; }
  .input { width: clamp(225px, 26vw, 364px); }
  .guide { border-left: 2px solid var(--accent-line); padding: 0 16px; margin: 2px 0 18px; }
  .guide p { display: flex; align-items: baseline; gap: 7px; max-width: 92ch; font-size: 12.5px; }
  .guide p + p { margin-top: 7px; }
  .mechanism { color: var(--text-3); }
  .guide :global(svg) { transform: translateY(2px); }
  @media (max-width: 1050px) {
    .line { gap: 12px; --range-width: 215px; --select-width: 202px; }
  }
</style>
