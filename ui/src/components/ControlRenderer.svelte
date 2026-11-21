<script lang="ts">
  import { Info, Lock, RotateCcw, SlidersHorizontal, Sparkles } from '@lucide/svelte'
  import type { Control, Json } from '../lib/types'
  import GlassSegmented from './GlassSegmented.svelte'
  import GlassSelect from './GlassSelect.svelte'
  import GlassSlider from './GlassSlider.svelte'
  import GlassToggle from './GlassToggle.svelte'

  interface Props {
    controls: Control[]
    /** True on per-game profile views so inherited vs override + reset-to-inherit controls show */
    inheritable?: boolean
    /** Optional set of control ids that have staged/unapplied edits (e.g. GPU Tuning privileged controls) */
    pendingIds?: Set<string>
    /** Optional map of staged values overriding control.value visually */
    pendingValues?: Record<string, Json>
    /** Optional override for live text input commit vs onChange */
    onchange: (control: Control, value: Json) => void
    onresetInherit?: (control: Control) => void
  }

  let {
    controls,
    inheritable = false,
    pendingIds,
    pendingValues,
    onchange,
    onresetInherit,
  }: Props = $props()

  let showAdvanced = $state(false)
  let textDrafts = $state<Record<string, string>>({})

  const advancedCount = $derived(controls.filter((c) => c.advanced).length)
  const visibleControls = $derived(showAdvanced ? controls : controls.filter((c) => !c.advanced))

  const groups = $derived.by(() => {
    const map = new Map<string, Control[]>()
    for (const c of visibleControls) {
      const list = map.get(c.group) ?? []
      list.push(c)
      map.set(c.group, list)
    }
    return [...map.entries()]
  })

  function effectiveValue(c: Control): Json {
    if (pendingValues && c.id in pendingValues) return pendingValues[c.id]
    return c.value
  }

  function shouldUseSegmented(c: Control): boolean {
    if (c.kind.type !== 'select') return false
    const opts = c.kind.options
    if (opts.length < 2 || opts.length > 4) return false
    const totalChars = opts.reduce((acc, o) => acc + o.label.length, 0)
    const anyDesc = opts.some((o) => Boolean(o.description))
    return !anyDesc && totalChars <= 38
  }

  function commitText(c: Control) {
    const draft = textDrafts[c.id]
    if (draft === undefined) return
    const current = String(effectiveValue(c) ?? '')
    if (draft !== current) {
      onchange(c, draft)
    }
  }
</script>

<div class="control-renderer">
  {#if advancedCount > 0}
    <div class="toolbar">
      <button
        type="button"
        class="adv-toggle"
        class:active={showAdvanced}
        onclick={() => (showAdvanced = !showAdvanced)}
      >
        <SlidersHorizontal size={13} />
        <span>{showAdvanced ? 'Hide advanced' : `Show advanced (${advancedCount})`}</span>
      </button>
    </div>
  {/if}

  {#each groups as [groupName, items], gIdx (groupName)}
    <section class="group glass-card stagger-item" style="--i: {gIdx}">
      <header class="group-header">
        <h3>{groupName}</h3>
      </header>

      <div class="rows">
        {#each items as c (c.id)}
          {@const val = effectiveValue(c)}
          {@const isPending = pendingIds?.has(c.id) ?? false}
          <div
            class="row"
            class:unavailable={!c.available}
            class:pending={isPending}
            title={!c.available && c.unavailableReason ? c.unavailableReason : undefined}
          >
            <div class="meta">
              <div class="label-line">
                <span class="label">{c.label}</span>

                {#if c.requiresPrivilege}
                  <span class="badge badge-warning" title="Requires root authorization (pkexec)">
                    <Lock size={10} />
                    <span>Auth</span>
                  </span>
                {/if}

                {#if isPending}
                  <span class="badge badge-accent">Pending</span>
                {/if}

                {#if c.applyTiming === 'next-launch'}
                  <span class="badge" title="Takes effect the next time the game launches">Next launch</span>
                {:else if c.applyTiming === 'restart'}
                  <span class="badge" title="Restart the game to apply">Restart</span>
                {/if}

                {#if inheritable && c.available}
                  {#if c.inherited}
                    <span class="badge badge-inherited" title="Inheriting value from Global DLSS Profile">
                      Inherited
                    </span>
                  {:else}
                    <span class="badge badge-accent">
                      <Sparkles size={10} />
                      <span>Override</span>
                    </span>
                    {#if onresetInherit}
                      <button
                        type="button"
                        class="inherit-reset"
                        title="Reset to inherit from Global Profile"
                        onclick={() => onresetInherit?.(c)}
                      >
                        <RotateCcw size={11} />
                        <span>Reset</span>
                      </button>
                    {/if}
                  {/if}
                {/if}
              </div>

              {#if c.description}
                <p class="desc">{c.description}</p>
              {/if}

              {#if !c.available && c.unavailableReason}
                <p class="unavail-reason">
                  <Info size={12} />
                  <span>{c.unavailableReason}</span>
                </p>
              {/if}
            </div>

            <div class="widget">
              {#if c.kind.type === 'toggle'}
                <GlassToggle
                  checked={Boolean(val)}
                  disabled={!c.available}
                  ariaLabel={c.label}
                  onchange={(v) => onchange(c, v)}
                />
              {:else if c.kind.type === 'slider'}
                <GlassSlider
                  value={Number(val ?? c.default ?? c.kind.min)}
                  min={c.kind.min}
                  max={c.kind.max}
                  step={c.kind.step}
                  unit={c.kind.unit}
                  disabled={!c.available}
                  ariaLabel={c.label}
                  onchange={(v) => onchange(c, v)}
                />
              {:else if c.kind.type === 'select'}
                {#if shouldUseSegmented(c)}
                  <GlassSegmented
                    options={c.kind.options}
                    value={val}
                    disabled={!c.available}
                    size="sm"
                    ariaLabel={c.label}
                    onchange={(v) => onchange(c, v)}
                  />
                {:else}
                  <GlassSelect
                    options={c.kind.options}
                    value={val}
                    disabled={!c.available}
                    ariaLabel={c.label}
                    onchange={(v) => onchange(c, v)}
                  />
                {/if}
              {:else if c.kind.type === 'text'}
                <input
                  type="text"
                  class="glass-input text-ctrl mono"
                  placeholder={c.kind.placeholder ?? ''}
                  disabled={!c.available}
                  aria-label={c.label}
                  value={textDrafts[c.id] ?? String(val ?? '')}
                  oninput={(e) => {
                    textDrafts = { ...textDrafts, [c.id]: (e.currentTarget as HTMLInputElement).value }
                  }}
                  onblur={() => commitText(c)}
                  onkeydown={(e) => {
                    if (e.key === 'Enter') {
                      commitText(c)
                      ;(e.currentTarget as HTMLInputElement).blur()
                    }
                  }}
                />
              {/if}
            </div>
          </div>
        {/each}
      </div>
    </section>
  {/each}
</div>

<style>
  .control-renderer {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .toolbar {
    display: flex;
    justify-content: flex-end;
    margin-bottom: -4px;
  }

  .adv-toggle {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 5px 11px;
    border-radius: 999px;
    border: 1px solid var(--glass-border);
    background: var(--surface-pill);
    color: var(--text-2);
    font-family: inherit;
    font-size: 12px;
    font-weight: 550;
    cursor: pointer;
    transition:
      background var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out),
      border-color var(--dur-fast) var(--ease-out);
  }

  .adv-toggle:hover {
    background: var(--glass-bg-hover);
    color: var(--text);
  }

  .adv-toggle.active {
    background: rgb(var(--accent-rgb) / 0.14);
    border-color: rgb(var(--accent-rgb) / 0.35);
    color: var(--text);
  }

  .group {
    padding: 0;
    z-index: 1;
  }

  .group:has(:global(.glass-select.open)),
  .group:focus-within {
    z-index: 25;
  }

  .group-header {
    padding: 13px 18px 9px;
    border-bottom: 1px solid var(--divider);
  }

  .group-header h3 {
    font-size: 11.5px;
    font-weight: 660;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--text-2);
  }

  .rows {
    display: flex;
    flex-direction: column;
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 18px;
    padding: 13px 18px;
    border-bottom: 1px solid var(--divider);
    transition: background var(--dur-fast) var(--ease-out);
  }

  .row:last-child {
    border-bottom: none;
  }

  .row:hover:not(.unavailable) {
    background: var(--surface-subtle);
  }

  .row.pending {
    background: rgb(var(--accent-rgb) / 0.06);
  }

  .row.unavailable {
    opacity: 0.62;
  }

  .meta {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
    flex: 1;
  }

  .label-line {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
  }

  .label {
    font-size: 13.5px;
    font-weight: 560;
    color: var(--text);
    letter-spacing: -0.005em;
  }

  .desc {
    font-size: 12px;
    color: var(--text-2);
    line-height: 1.4;
    max-width: 540px;
  }

  .unavail-reason {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    margin-top: 2px;
    font-size: 11.5px;
    color: var(--warning);
  }

  .badge-inherited {
    color: var(--text-3);
  }

  .inherit-reset {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 2px 7px;
    border-radius: 999px;
    border: 1px solid var(--divider);
    background: transparent;
    color: var(--text-2);
    font-family: inherit;
    font-size: 11px;
    font-weight: 550;
    cursor: pointer;
    transition:
      background var(--dur-fast),
      color var(--dur-fast),
      border-color var(--dur-fast);
  }

  .inherit-reset:hover {
    background: var(--glass-bg-hover);
    border-color: var(--glass-highlight);
    color: var(--text);
  }

  .widget {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    flex-shrink: 0;
  }

  .text-ctrl {
    width: 220px;
    font-size: 12px;
  }

  @media (max-width: 820px) {
    .row {
      flex-direction: column;
      align-items: stretch;
      gap: 10px;
    }

    .widget {
      justify-content: flex-start;
    }
  }
</style>
