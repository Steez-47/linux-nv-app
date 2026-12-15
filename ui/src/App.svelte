<script lang="ts">
  import { onDestroy, onMount } from 'svelte'
  import SettingsModal from './components/SettingsModal.svelte'
  import Sidebar from './components/Sidebar.svelte'
  import TitleBar from './components/TitleBar.svelte'
  import ToastHost from './components/ToastHost.svelte'
  import { sections } from './lib/navigation'
  import { app } from './lib/stores/app.svelte'
  import { telemetry } from './lib/stores/telemetry.svelte'
  import { updates } from './lib/stores/updates.svelte'
  import Dashboard from './pages/Dashboard.svelte'
  import DlssGlobal from './pages/DlssGlobal.svelte'
  import Games from './pages/Games.svelte'
  import GpuTuning from './pages/GpuTuning.svelte'
  import Overlay from './pages/Overlay.svelte'

  let scrollEl = $state<HTMLElement>()
  let compact = $state(localStorage.getItem('nvctl.compact') === 'true')

  function toggleSidebar() {
    compact = !compact
    localStorage.setItem('nvctl.compact', String(compact))
  }

  onMount(() => {
    void app.init().then(() => updates.init())
    void telemetry.start()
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
    if (e.defaultPrevented || e.isComposing) return
    if (app.settingsOpen || document.querySelector('dialog[open]')) {
      if (app.settingsOpen && (e.ctrlKey || e.metaKey) && e.key === ',') {
        e.preventDefault()
        app.closeSettings()
      }
      return
    }
    if (e.ctrlKey || e.metaKey) {
      if (e.key === ',') {
        e.preventDefault()
        app.openSettings()
      } else if (e.key.toLowerCase() === 'b') {
        e.preventDefault()
        toggleSidebar()
      } else if (e.key.toLowerCase() === 'f') {
        const search = scrollEl?.querySelector<HTMLInputElement>('input[type=search]')
        if (search) {
          e.preventDefault()
          search.focus()
          search.select()
        }
      }
    } else if (e.altKey) {
      const section = sections[Number(e.key) - 1]
      if (section) {
        e.preventDefault()
        app.navigate(section.id)
      }
    }
  }
</script>

<svelte:window onkeydown={onKeyDown} />

<div class="shell" class:compact>
  <Sidebar {compact} />
  <TitleBar {compact} {toggleSidebar} />
  <main bind:this={scrollEl}>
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
    --sidebar-width: clamp(174px, 17.5vw, 224px);
    --bar-height: 52px;
    --gutter: clamp(24px, 3vw, 50px);
    width: 100%;
    height: 100%;
    display: grid;
    grid-template-columns: var(--sidebar-width) minmax(0, 1fr);
    grid-template-rows: var(--bar-height) minmax(0, 1fr);
  }
  .compact { --sidebar-width: 62px; }
  main { overflow: auto; min-height: 0; }
  .stage-inner {
    margin: 0 auto;
    padding: 0 var(--gutter) 32px;
    max-width: 1400px;
  }
  @media (max-width: 1050px) {
    .shell { --gutter: 24px; --bar-height: 46px; }
  }
</style>
