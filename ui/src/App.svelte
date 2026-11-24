<script lang="ts">
  import { onDestroy, onMount } from 'svelte'
  import SettingsModal from './components/SettingsModal.svelte'
  import TitleBar from './components/TitleBar.svelte'
  import ToastHost from './components/ToastHost.svelte'
  import { app, type NavPage } from './lib/stores/app.svelte'
  import { telemetry } from './lib/stores/telemetry.svelte'
  import Dashboard from './pages/Dashboard.svelte'
  import DlssGlobal from './pages/DlssGlobal.svelte'
  import Games from './pages/Games.svelte'
  import GpuTuning from './pages/GpuTuning.svelte'
  import Overlay from './pages/Overlay.svelte'

  let scrollEl = $state<HTMLElement | null>(null)

  const SHORTCUT_PAGES: NavPage[] = ['dashboard', 'games', 'dlss-global', 'gpu-tuning', 'overlay']

  onMount(async () => {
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

  function onKeyDown(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key === ',') {
      e.preventDefault()
      if (app.settingsOpen) app.closeSettings()
      else app.openSettings()
      return
    }
    if (e.altKey && !e.ctrlKey && !e.metaKey) {
      const idx = Number(e.key) - 1
      if (idx >= 0 && idx < SHORTCUT_PAGES.length) {
        e.preventDefault()
        app.navigate(SHORTCUT_PAGES[idx])
      }
    }
  }
</script>

<svelte:window onkeydown={onKeyDown} />

<!-- STZ 0.1.03 · Wallpaper behind glass chrome (matching SVP / SIV) -->
<div class="wallpaper" aria-hidden="true">
  <div class="blob b1"></div>
  <div class="blob b2"></div>
  <div class="blob b3"></div>
  <div class="blob b4"></div>
</div>

<div class="shell">
  <TitleBar />

  <main bind:this={scrollEl} class="stage-scroll nv-scroll">
    <div class="stage-inner">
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
      {/if}
    </div>
  </main>

  <SettingsModal />
  <ToastHost />
</div>

<style>
  .shell {
    position: relative;
    z-index: 1;
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .stage-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding: var(--s-5) var(--s-6) var(--s-10);
  }

  .stage-inner {
    max-width: 1120px;
    margin: 0 auto;
    width: 100%;
  }

  @media (max-width: 820px) {
    .stage-scroll {
      padding: var(--s-4) var(--s-4) var(--s-8);
    }
  }
</style>
