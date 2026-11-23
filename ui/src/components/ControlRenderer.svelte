<script lang="ts">
  import { Info, Lock, RotateCcw, SlidersHorizontal } from '@lucide/svelte'
  import type { Control, Json } from '../lib/types'
  import GlassSegmented from './GlassSegmented.svelte'
  import GlassSelect from './GlassSelect.svelte'
  import GlassSlider from './GlassSlider.svelte'
  import GlassToggle from './GlassToggle.svelte'

  interface Props {
    controls: Control[]
    inheritable?: boolean
    pendingIds?: Set<string>
    pendingValues?: Record<string, Json>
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

<!-- STZ 7.1.01 · SVP/SIV settings-pane list groups -->
<div class="ctrl-sheet glass">
  {#if advancedCount > 0}
    <div class="ctrl-bar">
      <button
        type="button"
        class="btn btn--plain btn--sm pressable"
        aria-pressed={showAdvanced}
        onclick={() => (showAdvanced = !showAdvanced)}
      >
        <SlidersHorizontal size={13} />
        <span>{showAdvanced ? 'Hide advanced' : `Show advanced (${advancedCount})`}</span>
      </button>
    </div>
  {/if}

  {#each groups as [groupName, items] (groupName)}
    <section class="ctrl-group">
      <h3 class="sec-heading">{groupName}</h3>

      <div class="list nv-list ctrl-list">
        {#each items as c (c.id)}
          {@const val = effectiveValue(c)}
          {@const isPending = pendingIds?.has(c.id) ?? false}
          <div
            class="list-row ctrl-row"
            class:is-unavail={!c.available}
            class:is-pending={isPending}
            title={!c.available && c.unavailableReason ? c.unavailableReason : undefined}
          >
            <div class="lbl">
              <div class="lbl-head">
                <span>{c.label}</span>

                {#if c.requiresPrivilege}
                  <span class="badge tone-warn" title="Requires administrator authorization (pkexec)">
                    <Lock size={11} />
                    <span>Auth</span>
                  </span>
                {/if}

                {#if isPending}
                  <span class="badge tone-info">Pending</span>
                {/if}

                {#if c.applyTiming === 'next-launch'}
                  <span class="badge" title="Takes effect next time the game launches">Next launch</span>
                {:else if c.applyTiming === 'restart'}
                  <span class="badge" title="Restart the game to apply">Restart</span>
                {/if}

                {#if inheritable && c.available}
                  {#if c.inherited}
                    <span class="badge" title="Inherited from Global DLSS Profile">Inherited</span>
                  {:else}
                    <span class="badge tone-info">Override</span>
                    {#if onresetInherit}
                      <button
                        type="button"
                        class="btn btn--plain btn--sm pressable reset-btn"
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
                <small>{c.description}</small>
              {/if}

              {#if !c.available && c.unavailableReason}
                <small class="unavail-note">
                  <Info size={12} />
                  <span>{c.unavailableReason}</span>
                </small>
              {/if}
            </div>

            <div class="ctrl-widget">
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
                  class="input input--plain text-ctrl mono"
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
  .ctrl-sheet {
    padding: var(--s-5);
    border-radius: var(--r-xl);
    display: grid;
    gap: var(--s-4);
  }

  .ctrl-bar {
    display: flex;
    justify-content: flex-end;
    margin-bottom: calc(var(--s-3) * -1);
  }

  .ctrl-group {
    display: grid;
    gap: 2px;
    position: relative;
    z-index: 1;
  }

  .ctrl-group:has(:global(.nv-select.is-open)),
  .ctrl-group:focus-within {
    z-index: 20;
  }

  .ctrl-list {
    overflow: visible;
  }

  .ctrl-row.is-pending {
    background: var(--accent-soft);
  }

  .ctrl-row.is-unavail {
    opacity: 0.56;
  }

  .lbl-head {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
  }

  .lbl-head .badge {
    height: 20px;
    padding: 0 8px;
    font-size: 11px;
  }

  .reset-btn {
    height: 22px;
    padding: 0 8px;
    font-size: 11px;
  }

  .unavail-note {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    color: var(--warning) !important;
    margin-top: 2px;
  }

  .ctrl-widget {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    flex: none;
  }

  .text-ctrl {
    width: 228px;
    height: 36px;
    font-size: var(--t-caption);
  }

  @media (max-width: 780px) {
    .ctrl-row {
      flex-direction: column;
      align-items: stretch;
    }

    .ctrl-widget {
      justify-content: flex-start;
    }
  }
</style>
