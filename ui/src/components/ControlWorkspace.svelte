<script lang="ts">
  import {
    AlertTriangle,
    BookOpen,
    CheckCircle2,
    ChevronDown,
    Cpu,
    Fan,
    Flame,
    Gauge,
    Info,
    Layers,
    Monitor,
    RotateCcw,
    Search,
    SlidersHorizontal,
    Sparkles,
    Terminal,
    Wrench,
    X,
    Zap,
  } from '@lucide/svelte'
  import {
    DLSS_PRESET_REFERENCE,
    FEATURE_GROUPS,
    formatControlValue,
    getCategoryMeta,
    isControlModified,
    matchesControlQuery,
    resolveCategoryId,
    resolveEffectiveValue,
    type CategoryIconName,
    type CategoryMeta,
    type FeatureGroupMeta,
  } from '../lib/controlCatalog'
  import type { Control, Json } from '../lib/types'
  import ControlItem from './ControlItem.svelte'
  import GlassSegmented from './GlassSegmented.svelte'
  import GlassToggle from './GlassToggle.svelte'

  interface Props {
    controls: Control[]
    domain: 'profile' | 'gpu' | 'game-settings'
    /** Per-game mode: highlight Global inheritance vs per-game override */
    inheritable?: boolean
    /** Global control values so inherited controls show real effective state */
    inheritedValues?: Record<string, Json>
    /** Pending staged edits (GPU tuning) */
    pendingIds?: Set<string>
    pendingValues?: Record<string, Json>
    /** Single concise timing note shown in workspace header instead of repeating per row */
    timingHint?: string
    /** Optional controls forced available based on staged state (e.g. fanSpeed when fanMode is staged manual) */
    forceAvailableIds?: Set<string>
    onchange: (control: Control, value: Json) => void
    onresetInherit?: (control: Control) => void
  }

  let {
    controls,
    domain,
    inheritable = false,
    inheritedValues,
    pendingIds,
    pendingValues,
    timingHint,
    forceAvailableIds,
    onchange,
    onresetInherit,
  }: Props = $props()

  const ACTIVE_TAB = '__active__'

  let selectedCat = $state<string>('')
  let query = $state('')
  let showAdvanced = $state(false)
  let presetGuideOpen = $state(false)

  // Rail sliding liquid thumb
  let railBtnEls = $state<(HTMLButtonElement | null)[]>([])
  let thumbTop = $state(0)
  let thumbHeight = $state(38)
  let thumbReady = $state(false)

  function iconFor(name: CategoryIconName) {
    switch (name) {
      case 'sparkles':
        return Sparkles
      case 'layers':
        return Layers
      case 'gauge':
        return Gauge
      case 'terminal':
        return Terminal
      case 'cpu':
        return Cpu
      case 'zap':
        return Zap
      case 'flame':
        return Flame
      case 'fan':
        return Fan
      case 'monitor':
        return Monitor
      case 'sliders':
        return SlidersHorizontal
      default:
        return Wrench
    }
  }

  const advancedCount = $derived(controls.filter((c) => c.advanced).length)
  const visiblePool = $derived(showAdvanced ? controls : controls.filter((c) => !c.advanced))
  const isSearching = $derived(query.trim().length > 0)

  const searchResults = $derived.by(() => {
    if (!isSearching) return []
    // When searching, search across ALL controls (including advanced) so users never miss a setting
    return controls.filter((c) => matchesControlQuery(c, query))
  })

  // Group visible controls into future-proof categories
  interface CategoryBucket {
    meta: CategoryMeta
    controls: Control[]
    activeCount: number
  }

  const categories = $derived.by<CategoryBucket[]>(() => {
    const map = new Map<string, { fallbackName: string; list: Control[] }>()
    for (const c of visiblePool) {
      const catId = resolveCategoryId(c, domain)
      const existing = map.get(catId)
      if (existing) {
        existing.list.push(c)
      } else {
        map.set(catId, { fallbackName: c.group, list: [c] })
      }
    }

    const buckets: CategoryBucket[] = []
    for (const [catId, { fallbackName, list }] of map.entries()) {
      const meta = getCategoryMeta(catId, domain, fallbackName)
      const activeCount = list.filter((c) => {
        const eff = resolveEffectiveValue(c, inheritedValues, pendingValues)
        if (inheritable) return c.available && !c.inherited
        if (pendingIds?.has(c.id)) return true
        return c.available && isControlModified(c, eff)
      }).length
      buckets.push({ meta, controls: list, activeCount })
    }

    buckets.sort((a, b) => a.meta.order - b.meta.order || a.meta.label.localeCompare(b.meta.label))
    return buckets
  })

  // Active / modified digest across ALL controls (including advanced if modified)
  const activeDigest = $derived.by(() => {
    return controls.filter((c) => {
      const eff = resolveEffectiveValue(c, inheritedValues, pendingValues)
      if (pendingIds?.has(c.id)) return true
      if (inheritable) return (c.available || forceAvailableIds?.has(c.id)) && (!c.inherited || isControlModified(c, eff))
      return (c.available || forceAvailableIds?.has(c.id)) && isControlModified(c, eff)
    })
  })

  // Ensure a valid category is always selected
  const effectiveCatId = $derived.by(() => {
    if (selectedCat === ACTIVE_TAB) return ACTIVE_TAB
    if (categories.some((b) => b.meta.id === selectedCat)) return selectedCat
    return categories[0]?.meta.id ?? ACTIVE_TAB
  })

  const currentBucket = $derived(
    categories.find((b) => b.meta.id === effectiveCatId) ?? null,
  )

  const railItems = $derived.by(() => {
    const items: { id: string; label: string; icon: CategoryIconName; count: number; tone?: 'accent' }[] = []
    if (categories.length > 1) {
      items.push({
        id: ACTIVE_TAB,
        label: inheritable ? 'Active for game' : 'Active summary',
        icon: 'sparkles',
        count: activeDigest.length,
        tone: activeDigest.length > 0 ? 'accent' : undefined,
      })
    }
    for (const b of categories) {
      items.push({
        id: b.meta.id,
        label: b.meta.label,
        icon: b.meta.icon,
        count: b.activeCount,
        tone: b.activeCount > 0 ? 'accent' : undefined,
      })
    }
    return items
  })

  const activeRailIdx = $derived(
    Math.max(0, railItems.findIndex((i) => i.id === effectiveCatId)),
  )

  $effect(() => {
    void activeRailIdx
    void railItems.length
    requestAnimationFrame(() => {
      const btn = railBtnEls[activeRailIdx]
      if (btn) {
        thumbTop = btn.offsetTop
        thumbHeight = btn.offsetHeight
        thumbReady = true
      }
    })
  })

  // Structure controls inside a category into Feature Cards (master + children) + standalone controls
  interface ResolvedFeature {
    meta: FeatureGroupMeta
    master: Control | null
    children: Control[]
  }

  interface CategoryLayout {
    features: ResolvedFeature[]
    standalone: Control[]
  }

  function buildCategoryLayout(list: Control[], catId: string): CategoryLayout {
    const byId = new Map(list.map((c) => [c.id, c]))
    const claimed = new Set<string>()
    const features: ResolvedFeature[] = []

    const matchingGroups = FEATURE_GROUPS.filter((fg) => fg.category === catId).sort(
      (a, b) => a.order - b.order,
    )

    for (const fg of matchingGroups) {
      const master = fg.masterControlId ? byId.get(fg.masterControlId) ?? null : null
      const children = fg.childControlIds
        .map((id) => byId.get(id))
        .filter((c): c is Control => Boolean(c))

      if (master || children.length > 0) {
        if (master) claimed.add(master.id)
        for (const ch of children) claimed.add(ch.id)
        features.push({ meta: fg, master, children })
      }
    }

    const standalone = list.filter((c) => !claimed.has(c.id))
    return { features, standalone }
  }

  const currentLayout = $derived(
    currentBucket ? buildCategoryLayout(currentBucket.controls, currentBucket.meta.id) : null,
  )

  function isMasterActive(master: Control | null): boolean {
    if (!master) return true
    const val = resolveEffectiveValue(master, inheritedValues, pendingValues)
    if (master.kind.type === 'toggle') return Boolean(val)
    if (master.id === 'gpu.fanMode') return val === 'manual'
    return true
  }

  function masterGlobalValue(master: Control): Json {
    if (inheritedValues && master.id in inheritedValues) return inheritedValues[master.id]
    return master.default
  }

  const useSplitRail = $derived(railItems.length > 1)
</script>

<div class="cw">
  <!-- Workspace Top Filter Bar -->
  <div class="cw-toolbar">
    <div class="search cw-search" class:has-value={query.length > 0}>
      <span class="i-search" aria-hidden="true"><Search size={15} /></span>
      <input
        type="search"
        placeholder="Find a setting (e.g. ghosting, fps, hdr, fan)…"
        aria-label="Search settings"
        bind:value={query}
      />
      <button type="button" class="clear" aria-label="Clear search" onclick={() => (query = '')}>
        <X size={12} />
      </button>
    </div>

    <div class="cw-toolbar-right">
      {#if timingHint}
        <span class="cw-timing caption">{timingHint}</span>
      {/if}

      {#if advancedCount > 0}
        <button
          type="button"
          class="btn btn--sm pressable"
          class:btn--tinted={showAdvanced}
          class:btn--glass={!showAdvanced}
          aria-pressed={showAdvanced}
          onclick={() => (showAdvanced = !showAdvanced)}
        >
          <SlidersHorizontal size={13} />
          <span>{showAdvanced ? 'Advanced on' : `Advanced (${advancedCount})`}</span>
        </button>
      {/if}
    </div>
  </div>

  <!-- Search Results Mode -->
  {#if isSearching}
    <div class="cw-search-results">
      <div class="cw-stage-head">
        <div>
          <h2>Search results</h2>
          <p class="caption">
            {searchResults.length} setting{searchResults.length === 1 ? '' : 's'} matching “{query.trim()}”
          </p>
        </div>
        <button type="button" class="btn btn--glass btn--sm pressable" onclick={() => (query = '')}>
          Clear search
        </button>
      </div>

      {#if searchResults.length === 0}
        <div class="glass cw-empty">
          <div class="empty">
            <div class="orb"><Search size={22} /></div>
            <h4>No settings match “{query.trim()}”</h4>
            <p>Try searching by effect like “ghosting”, “latency”, “fps”, “fan”, or “hdr”.</p>
          </div>
        </div>
      {:else}
        <div class="cw-cards">
          {#each searchResults as c (c.id)}
            <ControlItem
              control={c}
              variant="card"
              {inheritable}
              {inheritedValues}
              {pendingIds}
              {pendingValues}
              forceAvailable={forceAvailableIds?.has(c.id) ?? false}
              {onchange}
              {onresetInherit}
            />
          {/each}
        </div>
      {/if}
    </div>

  <!-- Main 2-Pane Split Workspace -->
  {:else}
    <div class="cw-grid" class:no-rail={!useSplitRail}>
      {#if useSplitRail}
        <aside class="cw-rail-wrap">
          <nav class="mini-side cw-rail glass" aria-label="Setting categories">
            {#if thumbReady}
              <span
                class="liquid-thumb"
                style="transform: translateY({thumbTop}px); height: {thumbHeight}px"
                aria-hidden="true"
              ></span>
            {/if}

            {#each railItems as item, idx (item.id)}
              {@const Icon = iconFor(item.icon)}
              {@const active = effectiveCatId === item.id}
              <button
                bind:this={railBtnEls[idx]}
                type="button"
                aria-current={active ? 'true' : undefined}
                onclick={() => (selectedCat = item.id)}
              >
                <Icon size={16} />
                <span class="rail-lbl">{item.label}</span>
                {#if item.count > 0}
                  <span class="rail-count mono" class:is-accent={item.tone === 'accent'}>
                    {item.count}
                  </span>
                {/if}
              </button>
            {/each}
          </nav>
        </aside>
      {/if}

      <div class="cw-stage">
        {#if effectiveCatId === ACTIVE_TAB}
          <!-- Active Summary View: immediately answers "what is turned on right now?" -->
          <div class="cw-stage-head">
            <div>
              <h2>{inheritable ? 'What is active for this game' : 'Active settings'}</h2>
              <p class="caption">
                {#if inheritable}
                  Combined view of your custom overrides and non-default Global settings that will apply at launch.
                {:else}
                  Everything currently changed from factory or driver defaults. Click any category on the left to browse all options.
                {/if}
              </p>
            </div>
          </div>

          {#if activeDigest.length === 0}
            <div class="glass cw-empty">
              <div class="empty">
                <div class="orb"><CheckCircle2 size={24} /></div>
                <h4>Everything is on stock defaults</h4>
                <p>
                  No overrides or hardware changes are active yet. Pick a category on the left to customize settings.
                </p>
              </div>
            </div>
          {:else}
            <div class="cw-cards">
              {#each activeDigest as c (c.id)}
                <ControlItem
                  control={c}
                  variant="card"
                  {inheritable}
                  {inheritedValues}
                  {pendingIds}
                  {pendingValues}
                  forceAvailable={forceAvailableIds?.has(c.id) ?? false}
                  {onchange}
                  {onresetInherit}
                />
              {/each}
            </div>
          {/if}
        {:else if currentBucket && currentLayout}
          <!-- Focused Category View -->
          <div class="cw-stage-head">
            <div>
              <h2>{currentBucket.meta.label}</h2>
              <p class="caption">{currentBucket.meta.description}</p>
            </div>
          </div>

          <!-- Feature Cards (Master + Nested Children) -->
          {#each currentLayout.features as feat (feat.meta.id)}
            {@const master = feat.master}
            {@const masterOn = isMasterActive(master)}
            {@const masterEff = master ? resolveEffectiveValue(master, inheritedValues, pendingValues) : null}
            {@const masterPending = master ? (pendingIds?.has(master.id) ?? false) : false}
            {@const masterCustom = Boolean(master && inheritable && master.available && !master.inherited)}

            <section
              class="glass feat-card"
              class:is-active={masterOn && (master ? master.available : true)}
              class:is-pending={masterPending}
              class:is-override={masterCustom}
            >
              <header class="feat-head">
                <div class="feat-head-info">
                  <div class="feat-title-row">
                    <h3>{feat.meta.title}</h3>
                    {#if master}
                      {#if !master.available}
                        <span class="badge ci-badge">Unavailable</span>
                      {:else if masterPending}
                        <span class="badge tone-info ci-badge">Pending</span>
                      {:else if masterOn}
                        <span class="badge tone-ok ci-badge">
                          <span class="dot"></span>
                          <span>{master.id === 'gpu.fanMode' ? 'Manual' : 'Active'}</span>
                        </span>
                      {:else}
                        <span class="badge ci-badge">
                          {master.id === 'gpu.fanMode' ? 'Automatic' : 'App default'}
                        </span>
                      {/if}

                      {#if inheritable && master.available}
                        {#if master.inherited}
                          <span class="feat-origin mono">
                            Global · {formatControlValue(master, masterGlobalValue(master))}
                          </span>
                        {:else}
                          <span class="badge tone-info ci-badge">Custom</span>
                          {#if onresetInherit}
                            <button
                              type="button"
                              class="feat-reset pressable"
                              onclick={() => onresetInherit?.(master)}
                            >
                              <RotateCcw size={11} />
                              <span>Use Global</span>
                            </button>
                          {/if}
                        {/if}
                      {/if}
                    {/if}
                  </div>
                  <p class="feat-summary">{feat.meta.summary}</p>

                  {#if master && !master.available && master.unavailableReason}
                    <p class="feat-unavail">
                      <Info size={12} />
                      <span>{master.unavailableReason}</span>
                    </p>
                  {/if}
                </div>

                {#if master}
                  <div class="feat-master-ctrl">
                    {#if master.kind.type === 'toggle'}
                      <GlassToggle
                        checked={Boolean(masterEff)}
                        disabled={!master.available}
                        ariaLabel={master.label}
                        onchange={(v) => onchange(master, v)}
                      />
                    {:else if master.kind.type === 'select'}
                      <GlassSegmented
                        options={master.kind.options}
                        value={masterEff}
                        disabled={!master.available}
                        size="sm"
                        ariaLabel={master.label}
                        onchange={(v) => onchange(master, v)}
                      />
                    {/if}
                  </div>
                {/if}
              </header>

              {#if master && !masterOn && master.available && feat.meta.inactiveHint}
                <div class="feat-hint">
                  <Info size={13} />
                  <span>{feat.meta.inactiveHint}</span>
                </div>
              {/if}

              {#if feat.meta.id === 'feat-cooling' && masterOn}
                <div class="feat-warn">
                  <AlertTriangle size={13} />
                  <span>Manual mode disables the automatic fan curve — keep an eye on GPU temperature under load.</span>
                </div>
              {/if}

              {#if feat.children.length > 0}
                <div class="feat-children">
                  {#each feat.children as child (child.id)}
                    <ControlItem
                      control={child}
                      variant="nested"
                      {inheritable}
                      {inheritedValues}
                      {pendingIds}
                      {pendingValues}
                      dimmed={!masterOn}
                      forceAvailable={forceAvailableIds?.has(child.id) ?? false}
                      {onchange}
                      {onresetInherit}
                    />
                  {/each}
                </div>
              {/if}

              {#if feat.meta.showDlssPresetGuide}
                <div class="preset-guide-wrap">
                  <button
                    type="button"
                    class="preset-guide-btn"
                    aria-expanded={presetGuideOpen}
                    onclick={() => (presetGuideOpen = !presetGuideOpen)}
                  >
                    <BookOpen size={13} />
                    <span>DLSS Model Preset cheat sheet (Latest vs K / L / M vs E / C)</span>
                    <span class="pg-chev" class:open={presetGuideOpen}>
                      <ChevronDown size={14} />
                    </span>
                  </button>

                  {#if presetGuideOpen}
                    <div class="preset-guide-grid">
                      {#each DLSS_PRESET_REFERENCE as row (row.badge)}
                        <div class="pg-item">
                          <div class="pg-top">
                            <span class="badge mono" class:tone-info={row.family === 'Transformer'}>
                              {row.badge}
                            </span>
                            <span class="pg-fam">{row.family}</span>
                          </div>
                          <strong>{row.title}</strong>
                          <p>{row.summary}</p>
                        </div>
                      {/each}
                    </div>
                  {/if}
                </div>
              {/if}
            </section>
          {/each}

          <!-- Standalone Controls -->
          {#if currentLayout.standalone.length > 0}
            <div class="cw-cards">
              {#each currentLayout.standalone as c (c.id)}
                <ControlItem
                  control={c}
                  variant="card"
                  {inheritable}
                  {inheritedValues}
                  {pendingIds}
                  {pendingValues}
                  forceAvailable={forceAvailableIds?.has(c.id) ?? false}
                  {onchange}
                  {onresetInherit}
                />
              {/each}
            </div>
          {/if}

          <!-- Helpful note if hidden advanced controls exist in this category -->
          {#if !showAdvanced}
            {@const hiddenHere = controls.filter(
              (c) => c.advanced && resolveCategoryId(c, domain) === currentBucket.meta.id,
            )}
            {#if hiddenHere.length > 0}
              <button
                type="button"
                class="adv-reveal pressable"
                onclick={() => (showAdvanced = true)}
              >
                <SlidersHorizontal size={13} />
                <span>
                  {hiddenHere.length} advanced setting{hiddenHere.length === 1 ? '' : 's'} hidden in {currentBucket.meta.label}
                  ({hiddenHere.map((c) => c.label).join(', ')}) — click to show
                </span>
              </button>
            {/if}
          {/if}
        {/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .cw {
    display: grid;
    gap: var(--s-4);
  }

  .cw-toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
    flex-wrap: wrap;
  }

  .cw-search {
    max-width: 380px;
    flex: 1 1 240px;
  }

  .cw-search input {
    height: 36px;
    padding: 0 34px 0 36px;
    font-size: var(--t-caption);
  }

  .cw-search .i-search {
    display: inline-grid;
    place-items: center;
  }

  .cw-search .clear {
    right: 8px;
  }

  .cw-toolbar-right {
    display: flex;
    align-items: center;
    gap: var(--s-3);
    flex-wrap: wrap;
  }

  .cw-timing {
    font-size: var(--t-caption);
    color: var(--text-3);
  }

  .cw-grid {
    display: grid;
    grid-template-columns: 224px minmax(0, 1fr);
    gap: var(--s-5);
    align-items: start;
  }

  .cw-grid.no-rail {
    grid-template-columns: minmax(0, 1fr);
  }

  .cw-rail-wrap {
    position: sticky;
    top: 0;
  }

  .cw-rail {
    max-width: none;
    padding: 8px;
    border-radius: var(--r-xl);
  }

  .cw-rail .liquid-thumb {
    left: 8px;
    right: 8px;
  }

  .cw-rail button {
    padding: 0 10px;
    gap: 10px;
    text-align: left;
  }

  .rail-lbl {
    flex: 1;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .rail-count {
    font-size: 11px;
    font-weight: 600;
    min-width: 20px;
    height: 20px;
    padding: 0 6px;
    border-radius: var(--r-full);
    display: inline-grid;
    place-items: center;
    background: var(--fill-2);
    color: var(--text-2);
  }

  .rail-count.is-accent {
    background: var(--accent-soft);
    color: var(--accent-text);
  }

  .cw-stage,
  .cw-search-results {
    display: grid;
    gap: var(--s-4);
    min-width: 0;
  }

  .cw-stage-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--s-3);
    padding: 0 2px;
  }

  .cw-stage-head h2 {
    font-size: var(--t-title-2);
    color: var(--text-1);
    margin-bottom: 4px;
  }

  .cw-stage-head p {
    max-width: 64ch;
    line-height: 1.45;
  }

  .cw-cards {
    display: grid;
    gap: var(--s-3);
  }

  .cw-empty {
    padding: var(--s-8) var(--s-5);
    border-radius: var(--r-xl);
  }

  /* Feature Card */
  .feat-card {
    border-radius: var(--r-xl);
    overflow: visible;
    position: relative;
    z-index: 1;
  }

  .feat-card:has(:global(.nv-select.is-open)),
  .feat-card:focus-within {
    z-index: 25;
  }

  .feat-card.is-override,
  .feat-card.is-pending {
    box-shadow:
      var(--shadow-2),
      inset 0 0 0 var(--stroke-w) var(--accent-line);
  }

  .feat-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--s-4);
    padding: var(--s-4) var(--s-5);
  }

  .feat-head-info {
    flex: 1;
    min-width: 0;
    display: grid;
    gap: 5px;
  }

  .feat-title-row {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 7px;
  }

  .feat-title-row h3 {
    font-family: var(--font-body);
    font-size: var(--t-headline);
    font-weight: 650;
    letter-spacing: -0.01em;
    text-transform: none;
    color: var(--text-1);
  }

  .ci-badge {
    height: 20px;
    padding: 0 8px;
    font-size: 10.5px;
  }

  .feat-origin {
    display: inline-flex;
    align-items: center;
    height: 20px;
    padding: 0 8px;
    border-radius: var(--r-full);
    background: var(--fill);
    color: var(--text-3);
    font-size: 10.5px;
  }

  .feat-reset {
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

  .feat-reset:hover {
    background: var(--fill-2);
    color: var(--text-1);
  }

  .feat-summary {
    font-size: var(--t-caption);
    color: var(--text-2);
    line-height: 1.48;
    max-width: 60ch;
  }

  .feat-unavail {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 11.5px;
    color: var(--warning);
  }

  .feat-master-ctrl {
    flex: none;
    padding-top: 2px;
  }

  .feat-hint,
  .feat-warn {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0 var(--s-4) var(--s-3);
    padding: 8px 12px;
    border-radius: var(--r-md);
    font-size: var(--t-caption);
    line-height: 1.4;
  }

  .feat-hint {
    background: var(--fill);
    color: var(--text-2);
  }

  .feat-warn {
    background: var(--warning-soft);
    color: var(--warning);
  }

  .feat-children {
    margin: 0 var(--s-3) var(--s-3);
    border-radius: var(--r-lg);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
  }

  /* Inline DLSS Preset Cheat Sheet */
  .preset-guide-wrap {
    border-top: var(--stroke-w) solid var(--hairline);
  }

  .preset-guide-btn {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px var(--s-5);
    font-size: var(--t-caption);
    font-weight: 500;
    color: var(--text-2);
    text-align: left;
    transition: background-color var(--dur-1) var(--ease-out), color var(--dur-1) var(--ease-out);
  }

  .preset-guide-btn:hover {
    background: var(--fill);
    color: var(--text-1);
  }

  .pg-chev {
    margin-left: auto;
    display: inline-grid;
    place-items: center;
    transition: transform var(--dur-2) var(--spring);
  }

  .pg-chev.open {
    transform: rotate(180deg);
  }

  .preset-guide-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--s-2);
    padding: 0 var(--s-4) var(--s-4);
  }

  .pg-item {
    padding: 10px 12px;
    border-radius: var(--r-md);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
    display: grid;
    gap: 4px;
    align-content: start;
  }

  .pg-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
  }

  .pg-fam {
    font-size: 10.5px;
    color: var(--text-3);
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .pg-item strong {
    font-size: var(--t-caption);
    color: var(--text-1);
  }

  .pg-item p {
    font-size: 11.5px;
    color: var(--text-2);
    line-height: 1.4;
  }

  .adv-reveal {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 14px;
    border-radius: var(--r-md);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
    color: var(--text-2);
    font-size: var(--t-caption);
    text-align: left;
  }

  .adv-reveal:hover {
    background: var(--fill-2);
    color: var(--text-1);
  }

  @media (max-width: 860px) {
    .cw-grid {
      grid-template-columns: 1fr;
      gap: var(--s-3);
    }

    .cw-rail-wrap {
      position: static;
    }

    .cw-rail {
      display: flex;
      overflow-x: auto;
      gap: 4px;
    }

    .cw-rail .liquid-thumb {
      display: none;
    }

    .cw-rail button {
      flex: none;
    }

    .cw-rail button[aria-current='true'] {
      background: var(--accent-soft);
      box-shadow: inset 0 0 0 var(--stroke-w) var(--accent-line);
    }

    .preset-guide-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
