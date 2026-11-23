<script lang="ts">
  import { AlertTriangle, ChevronDown, RotateCcw, Terminal, Wand2 } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import ControlRenderer from '../components/ControlRenderer.svelte'
  import Skeleton from '../components/Skeleton.svelte'
  import { api, errorMessage } from '../lib/api'
  import { toasts } from '../lib/stores/toasts.svelte'
  import { GLOBAL_PROFILE_ID, type Control, type Json, type LaunchPreview } from '../lib/types'

  let controls = $state<Control[]>([])
  let preview = $state<LaunchPreview | null>(null)
  let loading = $state(true)
  let applyingRecommended = $state(false)
  let showEnvPreview = $state(false)

  const smoothMotionWarning = $derived(
    Boolean(controls.find((c) => c.id === 'nv.smoothMotion')?.value) &&
      Boolean(controls.find((c) => c.id === 'dlss.fg.override')?.value),
  )

  async function load() {
    loading = true
    try {
      const [ctls, prev] = await Promise.all([
        api.profileControls(GLOBAL_PROFILE_ID),
        api.launchPreview(GLOBAL_PROFILE_ID).catch(() => null),
      ])
      controls = ctls
      preview = prev
    } catch (e) {
      toasts.error(errorMessage(e))
    } finally {
      loading = false
    }
  }

  onMount(load)

  async function handleChange(control: Control, value: Json) {
    const prev = controls
    controls = controls.map((c) => (c.id === control.id ? { ...c, value } : c))
    try {
      await api.profileSetControl(GLOBAL_PROFILE_ID, control.id, value)
      const [fresh, freshPreview] = await Promise.all([
        api.profileControls(GLOBAL_PROFILE_ID),
        api.launchPreview(GLOBAL_PROFILE_ID).catch(() => null),
      ])
      controls = fresh
      preview = freshPreview
    } catch (e) {
      controls = prev
      toasts.error(errorMessage(e))
    }
  }

  async function applyRecommended() {
    applyingRecommended = true
    try {
      const recommended: [string, Json][] = [
        ['dlss.sr.override', true],
        ['dlss.sr.preset', 'render_preset_latest'],
        ['dlss.ngxUpdater', true],
        ['nv.reflex', true],
        ['wrap.gamemode', true],
      ]
      for (const [id, value] of recommended) {
        if (controls.some((c) => c.id === id)) {
          await api.profileSetControl(GLOBAL_PROFILE_ID, id, value)
        }
      }
      const [fresh, freshPreview] = await Promise.all([
        api.profileControls(GLOBAL_PROFILE_ID),
        api.launchPreview(GLOBAL_PROFILE_ID).catch(() => null),
      ])
      controls = fresh
      preview = freshPreview
      toasts.success('Applied recommended DLSS profile')
    } catch (e) {
      toasts.error(errorMessage(e))
    } finally {
      applyingRecommended = false
    }
  }

  async function resetDefaults() {
    try {
      controls = await api.profileReset(GLOBAL_PROFILE_ID)
      preview = await api.launchPreview(GLOBAL_PROFILE_ID).catch(() => null)
      toasts.success('Global profile reset to defaults')
    } catch (e) {
      toasts.error(errorMessage(e))
    }
  }
</script>

<div class="dlss-page page-enter">
  <div class="page-header">
    <div>
      <h1 class="page-title">DLSS Global</h1>
      <p class="page-subtitle">Default driver overrides inherited by wrapped Proton games unless customized per title.</p>
    </div>

    <div class="row">
      <button type="button" class="btn btn--glass btn--sm pressable" onclick={resetDefaults}>
        <RotateCcw size={14} />
        <span>Reset</span>
      </button>
      <button
        type="button"
        class="btn btn--filled btn--sm pressable"
        disabled={applyingRecommended}
        onclick={applyRecommended}
      >
        <Wand2 size={14} />
        <span>{applyingRecommended ? 'Applying…' : 'Apply recommended'}</span>
      </button>
    </div>
  </div>

  {#if smoothMotionWarning}
    <div class="banner tone-warn">
      <AlertTriangle size={18} />
      <div>
        <strong>Frame-generation conflict</strong>
        <p>Smooth Motion and DLSS Frame Generation are both enabled globally — avoid combining them on the same title.</p>
      </div>
    </div>
  {/if}

  {#if loading}
    <div class="glass skel-panel">
      <Skeleton height="36px" />
      <Skeleton height="36px" />
      <Skeleton height="36px" />
    </div>
  {:else}
    <ControlRenderer {controls} onchange={handleChange} />
  {/if}

  {#if preview}
    <section class="glass env-acc">
      <button
        type="button"
        class="acc-head"
        aria-expanded={showEnvPreview}
        onclick={() => (showEnvPreview = !showEnvPreview)}
      >
        <Terminal size={15} />
        <span>Effective global environment</span>
        <span class="badge mono">{preview.env.length} vars</span>
        {#each preview.wrappers as w}
          <span class="badge tone-info mono">{w}</span>
        {/each}
        <span class="env-chev" aria-hidden="true"><ChevronDown size={15} /></span>
      </button>

      {#if showEnvPreview}
        <div class="env-body">
          {#each preview.env as item (item.key)}
            <div class="env-line mono">
              <span class="k selectable">{item.key}</span>
              <span class="eq">=</span>
              <span class="v selectable">{item.value}</span>
            </div>
          {/each}
        </div>
      {/if}
    </section>
  {/if}
</div>

<style>
  .dlss-page {
    max-width: 820px;
    margin: 0 auto;
    display: grid;
    gap: var(--s-4);
  }

  .skel-panel {
    padding: var(--s-5);
    display: grid;
    gap: var(--s-3);
    border-radius: var(--r-xl);
  }

  .env-acc {
    border-radius: var(--r-lg);
    overflow: hidden;
  }

  .env-acc .acc-head {
    gap: var(--s-2);
  }

  .env-chev {
    margin-left: auto;
    display: inline-grid;
    place-items: center;
    color: var(--text-2);
    transition: transform var(--dur-2) var(--spring);
  }

  .env-acc .acc-head[aria-expanded='true'] .env-chev {
    transform: rotate(180deg);
  }

  .env-body {
    border-top: var(--stroke-w) solid var(--hairline);
    padding: var(--s-3) var(--s-4);
    display: grid;
    gap: 6px;
    background: var(--fill);
  }

  .env-line {
    font-size: var(--t-caption);
    display: flex;
    flex-wrap: wrap;
    gap: 2px;
  }

  .env-line .k {
    color: var(--text-2);
  }

  .env-line .eq {
    color: var(--text-3);
  }

  .env-line .v {
    color: var(--accent-text);
    font-weight: 600;
  }
</style>
