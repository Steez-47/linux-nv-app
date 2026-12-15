<script lang="ts">
  import { BookOpen, ChevronDown, Search, X } from '@lucide/svelte'
  import {
    DLSS_PRESET_REFERENCE, FEATURE_GROUPS, getCategoryMeta, isControlModified,
    matchesControlQuery, resolveCategoryId, resolveEffectiveValue,
    type CategoryMeta, type FeatureGroupMeta,
  } from '../lib/controlCatalog'
  import type { Control, Json } from '../lib/types'
  import ControlItem from './ControlItem.svelte'
  import Select from './Select.svelte'

  interface Props {
    controls: Control[]
    domain: 'profile' | 'gpu' | 'game-settings'
    inheritable?: boolean
    inheritedValues?: Record<string, Json>
    pendingValues?: Record<string, Json>
    forceAvailableIds?: Set<string>
    onchange: (control: Control, value: Json) => void
    onresetInherit?: (control: Control) => void
  }

  let {
    controls, domain, inheritable = false, inheritedValues, pendingValues, forceAvailableIds,
    onchange, onresetInherit,
  }: Props = $props()

  let category = $state('')
  let query = $state('')
  let advanced = $state(false)
  let changed = $state(false)
  let showGuide = $state(false)
  let workspace: HTMLDivElement
  const searching = $derived(!!query.trim())
  const hasAdvanced = $derived(controls.some((c) => c.advanced))

  function modified(c: Control) {
    if (pendingValues && c.id in pendingValues) return true
    if (inheritable && !c.inherited) return true
    return c.available && isControlModified(c, resolveEffectiveValue(c, inheritedValues))
  }

  const modifiedCount = $derived(controls.filter(modified).length)
  const categories = $derived.by(() => {
    const byId = new Map<string, CategoryMeta>()
    for (const c of controls) {
      const id = resolveCategoryId(c, domain)
      if (!byId.has(id)) byId.set(id, getCategoryMeta(id, domain, c.group))
    }
    return [...byId.values()].sort((a, b) => a.order - b.order || a.label.localeCompare(b.label))
  })

  interface Group {
    label: string
    items: Control[]
    feature?: FeatureGroupMeta
  }

  // Keep the parent context (e.g. which model preset) visible even in search results.
  const groups = $derived.by(() => {
    const result: Group[] = []
    for (const cat of categories) {
      if (!searching && category && category !== cat.id) continue
      const items = controls.filter((c) => {
        if (resolveCategoryId(c, domain) !== cat.id) return false
        if (searching) return matchesControlQuery(c, query)
        if (changed) return modified(c)
        return advanced || !c.advanced || (pendingValues && c.id in pendingValues)
      })
      const remaining = new Set(items)
      for (const feature of FEATURE_GROUPS.filter((f) => f.category === cat.id)) {
        const ids = [feature.masterControlId, ...feature.childControlIds]
        const members = items.filter((c) => ids.includes(c.id))
        if (!members.length) continue
        result.push({ label: feature.title, items: members, feature })
        members.forEach((c) => remaining.delete(c))
      }
      if (remaining.size) result.push({ label: cat.label, items: [...remaining] })
    }
    return result
  })

  function revealStart() {
    // A sticky filter bar should return to the first result when filtering mid-list.
    if (workspace.getBoundingClientRect().top < workspace.closest('main')!.getBoundingClientRect().top) {
      workspace.scrollIntoView({ block: 'start' })
    }
  }

  function clearFilters() {
    query = ''
    changed = false
    category = ''
    revealStart()
  }
</script>

<div bind:this={workspace}>
  <div class="filter-bar">
    <div class="search" class:has-value={query.length > 0}>
      <Search size={15} />
      <input type="search" placeholder="Search settings" aria-label="Search settings" bind:value={query}
        oninput={revealStart} onkeydown={(e) => { if (e.key === 'Escape') query = '' }} />
      {#if !query}<kbd>Ctrl F</kbd>{/if}
      {#if query}<button class="clear" aria-label="Clear search" onclick={() => (query = '')}><X size={14} /></button>{/if}
    </div>
    {#if searching}
      {@const count = groups.reduce((n, g) => n + g.items.length, 0)}
      <span class="caption" role="status">{count} {count === 1 ? 'result' : 'results'} across all settings</span>
    {:else}
      {#if categories.length > 1}
        <Select options={[{ value: '', label: 'All categories' }, ...categories.map((c) => ({ value: c.id, label: c.label }))]}
          value={category} ariaLabel="Setting category" onchange={(id) => { category = id; revealStart() }} />
      {/if}
      <label title={inheritable ? 'Show custom overrides and non-default global values' : 'Show non-default values and staged edits'}>
        <input type="checkbox" bind:checked={changed} onchange={revealStart} />
        {inheritable ? 'Active' : 'Changed'} ({modifiedCount})
      </label>
      {#if hasAdvanced}
        <label title={changed ? 'Changed settings already include advanced controls' : 'Show advanced controls'}>
          <input type="checkbox" disabled={changed} checked={advanced || changed}
            onchange={(e) => { advanced = e.currentTarget.checked; revealStart() }} />
          Advanced
        </label>
      {/if}
    {/if}
  </div>

  {#each groups as group (group.feature?.id ?? group.label)}
    <section aria-label={group.label}>
      <header>
        <h3>{group.label}</h3>
        {#if group.feature?.showDlssPresetGuide}
          <button class="guide-toggle" aria-expanded={showGuide} onclick={() => (showGuide = !showGuide)}>
            <BookOpen size={13} />Preset guide <ChevronDown size={13} />
          </button>
        {/if}
      </header>
      {#if group.feature?.showDlssPresetGuide && showGuide}
        <dl class="guide">
          {#each DLSS_PRESET_REFERENCE as row}
            <dt>{row.badge} · {row.family}</dt>
            <dd><strong>{row.title}</strong> {row.summary}</dd>
          {/each}
        </dl>
      {/if}
      {#each group.items as control (control.id)}
        <ControlItem {control} {inheritable} {inheritedValues} {pendingValues}
          forceAvailable={forceAvailableIds?.has(control.id) ?? false} {onchange} {onresetInherit} />
      {/each}
    </section>
  {:else}
    <div class="empty">
      <h3>{searching ? 'No matching settings' : changed ? 'No changes in this selection' : 'No settings to display'}</h3>
      {#if searching}<p>Try a feature name, a setting or a term like “latency”.</p>{/if}
      {#if searching || changed || category}
        <button class="btn btn--secondary" onclick={clearFilters}>Clear filters</button>
      {/if}
    </div>
  {/each}
</div>

<style>
  .filter-bar {
    position: sticky;
    top: 0;
    z-index: 3;
    background: var(--bg);
    display: flex;
    align-items: center;
    gap: 17px;
    padding: 14px 0;
    border-bottom: 1px solid var(--hairline);
    --select-width: 192px;
  }
  .search { flex: 1; min-width: 0; max-width: 380px; margin-right: auto; }
  kbd { margin-right: 2px; font-size: 10px; min-height: 18px; background: transparent; color: var(--text-3); }
  label { display: flex; align-items: center; gap: 7px; color: var(--text-2); font-size: 12.5px; cursor: pointer; }
  label:hover { color: var(--text-1); }
  label:has(:disabled) { color: var(--text-3); cursor: default; }
  input[type="checkbox"] { cursor: inherit; width: 14px; height: 14px; }
  section { margin: 23px 0 8px; }
  section + section { margin-top: 21px; }
  header {
    display: flex; align-items: center; justify-content: space-between;
    gap: 12px; padding-bottom: 8px; border-bottom: 1px solid var(--edge);
  }
  h3 { font-size: 15px; font-weight: 610; }
  .guide-toggle {
    display: inline-flex; align-items: center; gap: 6px;
    color: var(--text-2); font-size: 12px; font-weight: 460;
  }
  .guide-toggle:hover, .guide-toggle[aria-expanded="true"] { color: var(--accent); }
  .guide-toggle[aria-expanded="true"] :global(svg:last-child) { transform: rotate(180deg); }
  dl {
    padding: 15px 0; border-bottom: 1px solid var(--hairline);
    display: grid; grid-template-columns: auto 1fr; gap: 9px 20px; font-size: 12px;
  }
  dt { color: var(--accent); font-weight: 530; }
  dd { color: var(--text-2); }
  dd strong { display: block; color: var(--text-1); font-weight: 550; }
  @media (max-width: 1050px) {
    .filter-bar { gap: 12px; --select-width: 183px; }
  }
</style>
