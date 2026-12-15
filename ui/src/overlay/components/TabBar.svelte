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
</script>

<nav class="ov-tabs-wrap" aria-label="Overlay sections">
  <div class="ov-seg" role="tablist">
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

  .ov-seg {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    border-bottom: 1px solid var(--hairline);
  }

  .ov-seg button {
    color: var(--text-2);
    border-bottom: 2px solid transparent;
    height: 30px;
    padding: 0 4px;
    font-size: var(--t-caption);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
  }

  .ov-seg button[aria-selected='true'] {
    color: var(--accent-text);
    border-color: var(--accent);
  }
</style>
