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

<nav class="ov-tabs-wrap" aria-label="Overlay sections">
  <div class="ov-tabs" role="tablist">
    <div
      class="ov-tab-pill"
      style:transform="translateX({activeIdx * 100}%)"
      aria-hidden="true"
    ></div>

    {#each TABS as tab (tab.id)}
      <button
        type="button"
        role="tab"
        aria-selected={activeTab === tab.id}
        class="ov-tab-btn ov-focusable"
        class:active={activeTab === tab.id}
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

  .ov-tabs {
    position: relative;
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    padding: 3px;
    border-radius: 12px;
    background: var(--ov-surface-sunk);
    border: 1px solid var(--ov-border);
  }

  .ov-tab-pill {
    position: absolute;
    top: 3px;
    bottom: 3px;
    left: 3px;
    width: calc((100% - 6px) / 4);
    border-radius: 9px;
    background: linear-gradient(
      180deg,
      rgb(var(--accent-rgb) / 0.30) 0%,
      rgb(var(--accent-rgb) / 0.18) 100%
    );
    border: 1px solid rgb(var(--accent-rgb) / 0.5);
    box-shadow:
      0 1px 0 0 rgb(255 255 255 / 0.25) inset,
      0 2px 10px -2px rgb(var(--accent-rgb) / 0.35);
    transition: transform var(--dur-med) var(--ease-spring);
    pointer-events: none;
  }

  .ov-tab-btn {
    position: relative;
    z-index: 1;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    padding: 6px 4px;
    border: none;
    border-radius: 9px;
    background: transparent;
    color: var(--text-2);
    font-family: inherit;
    font-size: 11.5px;
    font-weight: 600;
    cursor: pointer;
    transition:
      color var(--dur-fast) var(--ease-out),
      transform var(--dur-fast) var(--ease-spring);
  }

  .ov-tab-btn:hover {
    color: var(--text);
  }

  .ov-tab-btn.active {
    color: var(--text);
    text-shadow: var(--ov-text-shadow);
  }

  .ov-tab-btn:active {
    transform: scale(0.96);
  }
</style>
