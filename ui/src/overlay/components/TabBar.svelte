<script lang="ts">
  import OverlayIcon, { type IconName } from './OverlayIcon.svelte'

  export type OverlayTab = 'dlss' | 'game' | 'gpu' | 'info'

  const TABS: { id: OverlayTab; label: string; icon: IconName }[] = [
    { id: 'dlss', label: 'DLSS', icon: 'sparkles' },
    { id: 'game', label: 'Game', icon: 'gamepad' },
    { id: 'gpu', label: 'GPU', icon: 'cpu' },
    { id: 'info', label: 'Info', icon: 'info' },
  ]

  let {
    activeTab,
    onSelect,
  }: {
    activeTab: OverlayTab
    onSelect: (tab: OverlayTab) => void
  } = $props()

  let activeIdx = $derived(Math.max(0, TABS.findIndex((t) => t.id === activeTab)))
</script>

<!-- STZ 2.4.01 · Segmented tab bar -->
<nav class="ov-tabs-wrap" aria-label="Overlay sections">
  <div class="seg seg--wide ov-seg" role="tablist">
    <span
      class="liquid-thumb"
      style="width: calc((100% - 6px) / 4); transform: translateX(calc({activeIdx} * 100% + 3px))"
      aria-hidden="true"
    ></span>

    {#each TABS as tab (tab.id)}
      {@const selected = activeTab === tab.id}
      <button
        type="button"
        role="tab"
        aria-selected={selected}
        class="ov-tab-btn ov-focusable"
        onclick={() => onSelect(tab.id)}
      >
        <OverlayIcon name={tab.icon} size={13} />
        <span>{tab.label}</span>
      </button>
    {/each}
  </div>
</nav>

<style>
  .ov-tabs-wrap {
    padding: 8px 14px 6px;
    flex-shrink: 0;
  }

  .ov-seg button {
    height: 30px;
    padding: 0 4px;
    font-size: var(--t-caption);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
  }

  .ov-seg button[aria-selected='true'] {
    color: var(--text-1);
  }

  .ov-seg .liquid-thumb {
    left: 0;
  }
</style>
