<script lang="ts">
  import { onDestroy, onMount } from 'svelte'
  import Sidebar from './components/Sidebar.svelte'
  import TitleBar from './components/TitleBar.svelte'
  import ToastHost from './components/ToastHost.svelte'
  import { app } from './lib/stores/app.svelte'
  import { telemetry } from './lib/stores/telemetry.svelte'
  import Dashboard from './pages/Dashboard.svelte'
  import DlssGlobal from './pages/DlssGlobal.svelte'
  import Games from './pages/Games.svelte'
  import GpuTuning from './pages/GpuTuning.svelte'
  import Overlay from './pages/Overlay.svelte'
  import Settings from './pages/Settings.svelte'

  let scrollEl = $state<HTMLElement | null>(null)

  onMount(async () => {
    // Independent: a failure in one must never block the other (e.g. live telemetry).
    await Promise.allSettled([app.init(), telemetry.start(0)])
  })

  onDestroy(() => {
    telemetry.stop()
    app.destroy()
  })

  $effect(() => {
    void app.route.page
    void app.route.gameId
    scrollEl?.scrollTo({ top: 0 })
  })
</script>

<div class="window-shell">
  <!-- Ambient refractive gradient orbs behind glass surfaces -->
  <div class="ambient-layer" aria-hidden="true">
    <div class="blob blob-1"></div>
    <div class="blob blob-2"></div>
    <div class="blob blob-3"></div>
  </div>

  <TitleBar />

  <div class="workspace">
    <Sidebar />

    <main bind:this={scrollEl} class="content">
      <div class="content-inner">
        {#if app.route.page === 'dashboard'}
          <Dashboard />
        {:else if app.route.page === 'games'}
          <Games />
        {:else if app.route.page === 'dlss-global'}
          <DlssGlobal />
        {:else if app.route.page === 'gpu-tuning'}
          <GpuTuning />
        {:else if app.route.page === 'overlay'}
          <Overlay />
        {:else if app.route.page === 'settings'}
          <Settings />
        {/if}
      </div>
    </main>
  </div>

  <ToastHost />
</div>

<style>
  .window-shell {
    position: relative;
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    border-radius: var(--radius-lg);
    overflow: hidden;
    background: var(--bg-gradient);
    border: 1px solid var(--window-border);
    box-shadow: 0 1px 0 0 rgb(255 255 255 / 0.16) inset;
  }

  .ambient-layer {
    position: absolute;
    inset: 0;
    overflow: hidden;
    pointer-events: none;
    z-index: 0;
    contain: strict;
  }

  .blob {
    position: absolute;
    border-radius: 50%;
    opacity: 0.72;
  }

  .blob-1 {
    width: 640px;
    height: 640px;
    top: -220px;
    left: -160px;
    background: radial-gradient(
      circle,
      rgb(var(--accent-rgb) / 0.28) 0%,
      rgb(var(--accent-rgb) / 0.11) 36%,
      transparent 70%
    );
    animation: drift1 26s ease-in-out infinite alternate;
  }

  .blob-2 {
    width: 600px;
    height: 600px;
    top: -20px;
    right: -190px;
    background: radial-gradient(
      circle,
      rgb(76 138 255 / 0.22) 0%,
      rgb(76 138 255 / 0.08) 38%,
      transparent 70%
    );
    animation: drift2 32s ease-in-out infinite alternate;
  }

  .blob-3 {
    width: 660px;
    height: 540px;
    bottom: -230px;
    left: 28%;
    background: radial-gradient(
      circle,
      rgb(146 96 255 / 0.18) 0%,
      rgb(146 96 255 / 0.06) 38%,
      transparent 70%
    );
    animation: drift3 29s ease-in-out infinite alternate;
  }

  :root[data-theme="light"] .blob {
    opacity: 0.85;
  }

  :root[data-reduce-transparency="true"] .ambient-layer {
    display: none;
  }

  :root[data-reduce-motion="true"] .blob {
    animation: none;
  }

  @media (prefers-reduced-motion: reduce) {
    .blob {
      animation: none;
    }
  }

  @keyframes drift1 {
    from { transform: translate(0, 0) scale(1); }
    to { transform: translate(65px, 42px) scale(1.1); }
  }

  @keyframes drift2 {
    from { transform: translate(0, 0) scale(1); }
    to { transform: translate(-55px, 60px) scale(1.08); }
  }

  @keyframes drift3 {
    from { transform: translate(0, 0) scale(1); }
    to { transform: translate(40px, -45px) scale(1.06); }
  }

  .workspace {
    position: relative;
    z-index: 1;
    flex: 1;
    min-height: 0;
    display: flex;
  }

  .content {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding: 22px 26px 32px;
  }

  .content-inner {
    max-width: 1080px;
    margin: 0 auto;
    width: 100%;
  }

  @media (max-width: 980px) {
    .content {
      padding: 18px 18px 28px;
    }
  }
</style>
