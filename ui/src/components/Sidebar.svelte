<script lang="ts">
  import { ArrowDownToLine, Gamepad2, Gpu, Settings } from '@lucide/svelte'
  import { sections } from '../lib/navigation'
  import { app } from '../lib/stores/app.svelte'
  import { telemetry } from '../lib/stores/telemetry.svelte'
  import { updates } from '../lib/stores/updates.svelte'
  import GameCover from './GameCover.svelte'

  let { compact }: { compact: boolean } = $props()
  const latest = $derived(telemetry.latest(app.selectedGpuIndex))
  const running = $derived(app.activeGame)
  const recent = $derived(app.games
    .filter((game) => game.lastPlayed || game.id === running?.gameId)
    .sort((a, b) => Number(b.id === running?.gameId) - Number(a.id === running?.gameId)
      || (b.lastPlayed ?? 0) - (a.lastPlayed ?? 0))
    .slice(0, 4))
  const gpuName = $derived(app.selectedGpu?.name.replace(/^NVIDIA\s+(GeForce\s+)?/i, ''))
</script>

<aside class:compact>
  <div class="brand" data-tauri-drag-region>
    <img src="/favicon.svg" width="34" height="34" alt="" draggable="false" />
    {#if !compact}<span>NV Control</span>{/if}
  </div>

  <div class="scroll">
    <nav aria-label="Main">
      {#each sections as item, i (item.id)}
        {@const Icon = item.icon}
        <button type="button" class="nav" title="{item.label} (Alt+{i+1})" aria-label={item.label}
          aria-current={app.route.page === item.id && !app.route.gameId ? 'page' : undefined}
          onclick={() => app.navigate(item.id)}>
          <Icon size={18} />
          {#if !compact}
            <span>{item.label}</span>
            {#if item.id === 'games' && !app.libraryLoading && !app.libraryError}
              <small class="count tabular">{app.games.length}</small>
            {:else if item.id === 'overlay' && app.overlayStatus?.visible}
              <span class="live" title="Visible"></span>
            {/if}
          {/if}
        </button>
      {/each}
    </nav>
    {#if recent.length || running}
      <nav class="recent" aria-label="Recent games">
        {#if !compact}<h2>Recent games</h2>{/if}
        {#if running && !recent.some((game) => game.id === running?.gameId)}
          <button class="nav game" title={running.name} aria-label={running.name} onclick={() => app.navigate('games')}>
            <Gamepad2 size={18} />
            {#if !compact}<span class="name">{running.name}</span><span class="live"></span>{/if}
          </button>
        {/if}
        {#each recent as game (game.id)}
          {@const active = game.id === running?.gameId}
          <button class="nav game" title="{game.name}{active ? ' · Running' : ''}" aria-label={game.name}
            aria-current={app.route.gameId === game.id ? 'page' : undefined} onclick={() => app.openGame(game.id)}>
            <span class="thumb"><GameCover {game} /></span>
            {#if !compact}
              <span class="name">{game.name}</span>
              {#if active}<span class="live" title="Running"></span>{/if}
            {/if}
          </button>
        {/each}
      </nav>
    {/if}
  </div>

  <footer>
    {#if gpuName}
      <button class="nav device" aria-label="View GPU overview" onclick={() => app.navigate('dashboard')} title={app.selectedGpu?.name}>
        <Gpu size={19} />
        {#if !compact}
          <span class="name">
            {gpuName}
            <span class="readout tabular">
              {app.formatTemp(latest?.temperatureC)}
              <span>·</span>
              {latest?.gpuUtilPct == null ? '—' : `${latest.gpuUtilPct}%`}
              <span>·</span>
              {latest?.powerDrawW == null ? '—' : `${Math.round(latest.powerDrawW)} W`}
            </span>
          </span>
        {/if}
      </button>
    {/if}
    {#if updates.notice}
      <button class="nav update" title={updates.notice} aria-label={updates.notice} onclick={() => app.openSettings('updates')}>
        <ArrowDownToLine size={18} />
        {#if !compact}<span>{updates.notice}</span>{/if}
      </button>
    {/if}
    <button class="nav settings" title="Settings (Ctrl+,)" aria-label="Settings" onclick={() => app.openSettings()}>
      <Settings size={18} />
      {#if !compact}
        <span>Settings</span>
        <small class="count">Ctrl ,</small>
      {/if}
    </button>
  </footer>
</aside>

<style>
  aside {
    grid-row: 1 / -1;
    background: var(--rail);
    border-right: 1px solid var(--hairline);
    display: flex;
    flex-direction: column;
    min-width: 0;
    --inset: clamp(9px, 1vw, 14px);
  }
  .brand {
    display: flex;
    gap: 9px;
    align-items: center;
    padding-left: calc(var(--inset) + 5px);
    min-height: var(--bar-height);
    letter-spacing: -.04em;
    font-size: 17px;
    font-weight: 660;
  }
  .brand > * { pointer-events: none; }
  .scroll { flex: 1; overflow-y: auto; padding: 20px var(--inset); }
  nav { display: flex; flex-direction: column; gap: 3px; }
  .nav {
    padding: 0 11px;
    min-height: 39px;
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    color: var(--text-2);
    font-size: 13px;
    letter-spacing: -.006em;
    font-weight: 500;
    text-align: left;
    border-radius: 6px;
  }
  .nav :global(svg) { color: var(--text-3); }
  .nav:hover { color: var(--text-1); background: var(--fill); }
  .nav[aria-current] { color: var(--accent); background: var(--accent-soft); font-weight: 570; }
  .nav:is([aria-current], :hover) :global(svg) { color: inherit; }
  .count { margin-left: auto; color: var(--text-3); font-size: 11.5px; }
  .recent { margin-top: 23px; border-top: 1px solid var(--hairline); padding-top: 21px; }
  h2 {
    font-size: 10.5px;
    letter-spacing: .09em;
    color: var(--text-3);
    text-transform: uppercase;
    font-weight: 610;
    padding: 0 11px 8px;
  }
  .game { min-height: 36px; font-size: 12.5px; font-weight: 460; gap: 10px; }
  .thumb { width: 22px; height: 24px; font-size: 10px; flex: none; border-radius: 4px; }
  .name { white-space: nowrap; text-overflow: ellipsis; overflow: hidden; min-width: 0; }
  .live { width: 6px; height: 6px; background: var(--success); border-radius: 50%; flex: none; margin-left: auto; }
  footer { padding: 0 var(--inset) 12px; }
  .device { padding-block: 10px; font-size: 12px; font-weight: 580; margin-bottom: 7px; }
  .readout { margin-top: 3px; display: flex; gap: 5px; color: var(--text-3); font-size: 11px; font-weight: 450; }
  .settings { position: relative; margin-top: 17px; }
  .nav.update { color: var(--accent); }
  .settings::before { content: ''; position: absolute; top: -9px; left: 0; right: 0; border-top: 1px solid var(--hairline); }
  .compact { --inset: 10px; }
  .compact .brand, .compact .nav { justify-content: center; padding-inline: 0; }
  @media (max-width: 1040px) {
    .nav { padding-inline: 8px; gap: 9px; }
    .device { font-size: 11.5px; }
  }
  @media (max-height: 675px) {
    .scroll { padding-top: 12px; }
    .recent { margin-top: 16px; padding-top: 16px; }
    .nav { min-height: 35px; }
  }
</style>
