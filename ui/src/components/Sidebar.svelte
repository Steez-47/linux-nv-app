<script lang="ts">
  import {
    Cpu,
    Gamepad2,
    Gauge,
    Layers,
    LayoutDashboard,
    Settings,
    Sparkles,
  } from '@lucide/svelte'
  import { app, type NavPage } from '../lib/stores/app.svelte'
  import { telemetry } from '../lib/stores/telemetry.svelte'

  interface NavItem {
    id: NavPage
    label: string
    icon: typeof LayoutDashboard
  }

  const NAV_ITEMS: NavItem[] = [
    { id: 'dashboard', label: 'Dashboard', icon: LayoutDashboard },
    { id: 'games', label: 'Games', icon: Gamepad2 },
    { id: 'dlss-global', label: 'DLSS Global', icon: Sparkles },
    { id: 'gpu-tuning', label: 'GPU Tuning', icon: Gauge },
    { id: 'overlay', label: 'Overlay', icon: Layers },
    { id: 'settings', label: 'Settings', icon: Settings },
  ]

  const latest = $derived(telemetry.latest(app.selectedGpuIndex))
  const shortGpuName = $derived(
    app.selectedGpu?.name.replace(/^NVIDIA\s+GeForce\s+/i, '') ?? 'No GPU',
  )
</script>

<aside class="sidebar" class:collapsed={app.sidebarCollapsed} aria-label="Main navigation">
  <nav class="nav-list">
    {#each NAV_ITEMS as item (item.id)}
      {@const active = app.route.page === item.id}
      {@const Icon = item.icon}
      <button
        type="button"
        class="nav-item"
        class:active
        title={app.sidebarCollapsed ? item.label : undefined}
        aria-current={active ? 'page' : undefined}
        onclick={() => app.navigate(item.id)}
      >
        <span class="nav-icon">
          <Icon size={18} strokeWidth={active ? 2.1 : 1.8} />
        </span>

        {#if !app.sidebarCollapsed}
          <span class="nav-label">{item.label}</span>
          {#if item.id === 'games' && app.gamesCount !== null}
            <span class="nav-count mono">{app.gamesCount}</span>
          {/if}
        {/if}
      </button>
    {/each}
  </nav>

  <div class="sidebar-footer">
    <button
      type="button"
      class="gpu-chip"
      title={app.selectedGpu ? `${app.selectedGpu.name} — Driver ${app.selectedGpu.driverVersion}` : 'GPU status'}
      onclick={() => app.navigate('dashboard')}
    >
      <div class="gpu-chip-icon">
        <Cpu size={15} />
      </div>
      {#if !app.sidebarCollapsed}
        <div class="gpu-chip-meta">
          <div class="gpu-chip-name">{shortGpuName}</div>
          <div class="gpu-chip-stats mono">
            <span>{app.formatTemp(latest?.temperatureC)}</span>
            <span class="sep">·</span>
            <span>{latest?.gpuUtilPct ?? 0}%</span>
            <span class="sep">·</span>
            <span>{latest?.pstate ?? '—'}</span>
          </div>
        </div>
      {/if}
    </button>
  </div>
</aside>

<style>
  .sidebar {
    width: 216px;
    padding: 12px 10px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 12px;
    border-right: 1px solid var(--divider);
    flex-shrink: 0;
    position: relative;
    isolation: isolate;
    transition: width var(--dur-med) var(--ease-out);
  }

  .sidebar::before {
    content: '';
    position: absolute;
    inset: 0;
    z-index: -1;
    background: var(--sidebar-bg);
    backdrop-filter: blur(var(--glass-blur)) saturate(var(--glass-saturate));
    -webkit-backdrop-filter: blur(var(--glass-blur)) saturate(var(--glass-saturate));
    pointer-events: none;
  }

  .sidebar.collapsed {
    width: 66px;
    padding: 12px 9px;
  }

  .nav-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .nav-item {
    position: relative;
    display: flex;
    align-items: center;
    gap: 11px;
    height: 39px;
    padding: 0 11px;
    border-radius: var(--radius-sm);
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-2);
    font-family: inherit;
    font-size: 13.5px;
    font-weight: 530;
    cursor: pointer;
    text-align: left;
    transition:
      background var(--dur-fast) var(--ease-out),
      border-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out),
      transform var(--dur-fast) var(--ease-spring),
      box-shadow var(--dur-fast) var(--ease-out);
  }

  .sidebar.collapsed .nav-item {
    justify-content: center;
    padding: 0;
  }

  .nav-item:hover:not(.active) {
    background: var(--surface-pill);
    color: var(--text);
  }

  .nav-item:active {
    transform: scale(0.97);
  }

  .nav-item.active {
    background: var(--glass-bg-strong);
    border-color: var(--glass-border);
    color: var(--text);
    font-weight: 600;
    box-shadow:
      0 1px 0 0 rgb(255 255 255 / 0.18) inset,
      0 6px 18px -8px rgb(0 0 0 / 0.45);
  }

  .nav-item.active::before {
    content: '';
    position: absolute;
    left: 4px;
    top: 9px;
    bottom: 9px;
    width: 3px;
    border-radius: 999px;
    background: var(--accent);
    box-shadow: 0 0 10px rgb(var(--accent-rgb) / 0.85);
  }

  .sidebar.collapsed .nav-item.active::before {
    left: 2px;
  }

  .nav-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    transition: color var(--dur-fast);
  }

  .nav-item.active .nav-icon {
    color: var(--accent);
  }

  .nav-label {
    flex: 1;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .nav-count {
    font-size: 11px;
    color: var(--text-3);
    padding: 1px 6px;
    border-radius: 999px;
    background: var(--surface-subtle);
  }

  .sidebar-footer {
    padding-top: 8px;
    border-top: 1px solid var(--divider);
  }

  .gpu-chip {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 9px 10px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--glass-border);
    background: var(--surface-subtle);
    color: var(--text);
    font-family: inherit;
    text-align: left;
    cursor: pointer;
    transition:
      background var(--dur-fast),
      border-color var(--dur-fast),
      transform var(--dur-fast) var(--ease-spring);
  }

  .sidebar.collapsed .gpu-chip {
    justify-content: center;
    padding: 9px 0;
  }

  .gpu-chip:hover {
    background: var(--glass-bg-hover);
    border-color: var(--glass-highlight);
  }

  .gpu-chip:active {
    transform: scale(0.98);
  }

  .gpu-chip-icon {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: rgb(var(--accent-rgb) / 0.14);
    color: var(--accent);
    flex-shrink: 0;
  }

  .gpu-chip-meta {
    min-width: 0;
    flex: 1;
  }

  .gpu-chip-name {
    font-size: 12px;
    font-weight: 600;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .gpu-chip-stats {
    font-size: 11px;
    color: var(--text-2);
    display: flex;
    align-items: center;
    gap: 4px;
    margin-top: 1px;
  }

  .sep {
    color: var(--text-3);
  }
</style>
