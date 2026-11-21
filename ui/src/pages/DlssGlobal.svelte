<script lang="ts">
  import {
    AlertTriangle,
    ChevronDown,
    ChevronRight,
    Cpu,
    RotateCcw,
    Sparkles,
    Terminal,
    Wand2,
    Zap,
  } from '@lucide/svelte'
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
      toasts.success('Applied Recommended DLSS Transformer profile')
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
      <h1 class="page-title">DLSS Global Profile</h1>
      <p class="page-subtitle">Default driver overrides inherited by every wrapped Proton game unless customized per title.</p>
    </div>

    <div class="header-actions">
      <button type="button" class="btn" onclick={resetDefaults}>
        <RotateCcw size={14} />
        <span>Reset defaults</span>
      </button>
      <button type="button" class="btn btn-primary" disabled={applyingRecommended} onclick={applyRecommended}>
        <Wand2 size={14} />
        <span>{applyingRecommended ? 'Applying…' : 'Apply Recommended'}</span>
      </button>
    </div>
  </div>

  <!-- Preset Explainer Cards -->
  <section class="explainer-grid">
    <div class="exp-card glass-card stagger-item" style="--i: 0">
      <div class="exp-head">
        <span class="exp-icon accent"><Sparkles size={15} /></span>
        <h3>Latest / Recommended</h3>
      </div>
      <p>Automatically selects NVIDIA's newest Transformer model (DLSS 4.5+). Best overall image stability and edge clarity.</p>
    </div>

    <div class="exp-card glass-card stagger-item" style="--i: 1">
      <div class="exp-head">
        <span class="exp-icon info"><Cpu size={15} /></span>
        <h3>Transformer (K · L · M)</h3>
      </div>
      <p>Next-generation attention architecture. Preset <strong>K</strong> (2nd gen) sharply reduces ghosting; <strong>L / M</strong> tune motion clarity.</p>
    </div>

    <div class="exp-card glass-card stagger-item" style="--i: 2">
      <div class="exp-head">
        <span class="exp-icon muted"><Zap size={15} /></span>
        <h3>CNN Presets (E · C)</h3>
      </div>
      <p>Classic convolutional models with slightly lower compute overhead. <strong>E</strong> balances stability; <strong>C</strong> favors fast-paced motion.</p>
    </div>
  </section>

  {#if smoothMotionWarning}
    <div class="alert-banner warning">
      <AlertTriangle size={15} />
      <span>Smooth Motion and DLSS Frame Generation are both enabled globally — avoid combining them on the same title.</span>
    </div>
  {/if}

  {#if loading}
    <div class="glass-card" style="padding: 20px; display: flex; flex-direction: column; gap: 12px">
      <Skeleton height="36px" />
      <Skeleton height="36px" />
      <Skeleton height="36px" />
    </div>
  {:else}
    <ControlRenderer {controls} onchange={handleChange} />
  {/if}

  {#if preview}
    <section class="glass-card env-drawer">
      <button type="button" class="drawer-btn" onclick={() => (showEnvPreview = !showEnvPreview)}>
        <div class="drawer-left">
          {#if showEnvPreview}
            <ChevronDown size={15} />
          {:else}
            <ChevronRight size={15} />
          {/if}
          <Terminal size={15} />
          <span>Effective global environment</span>
          <span class="badge mono">{preview.env.length} vars</span>
        </div>
        <div class="drawer-right">
          {#each preview.wrappers as w}
            <span class="badge badge-accent mono">{w}</span>
          {/each}
        </div>
      </button>

      {#if showEnvPreview}
        <div class="drawer-body">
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
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .header-actions {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .explainer-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 12px;
  }

  .exp-card {
    padding: 15px 16px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .exp-head {
    display: flex;
    align-items: center;
    gap: 9px;
  }

  .exp-head h3 {
    font-size: 13.5px;
    font-weight: 630;
    color: var(--text);
  }

  .exp-icon {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .exp-icon.accent {
    background: rgb(var(--accent-rgb) / 0.16);
    color: var(--accent);
  }

  .exp-icon.info {
    background: rgb(96 165 250 / 0.16);
    color: var(--info);
  }

  .exp-icon.muted {
    background: var(--surface-pill);
    color: var(--text-2);
  }

  .exp-card p {
    font-size: 12px;
    color: var(--text-2);
    line-height: 1.48;
  }

  .exp-card strong {
    color: var(--text);
  }

  .alert-banner {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 12px 15px;
    border-radius: var(--radius-md);
    font-size: 12.5px;
    background: rgb(255 184 77 / 0.13);
    border: 1px solid rgb(255 184 77 / 0.34);
    color: var(--text);
  }

  .env-drawer {
    overflow: hidden;
  }

  .drawer-btn {
    width: 100%;
    padding: 13px 18px;
    border: none;
    background: transparent;
    color: var(--text);
    font-family: inherit;
    font-size: 13px;
    font-weight: 600;
    display: flex;
    align-items: center;
    justify-content: space-between;
    cursor: pointer;
  }

  .drawer-btn:hover {
    background: var(--surface-subtle);
  }

  .drawer-left,
  .drawer-right {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }

  .drawer-body {
    border-top: 1px solid var(--divider);
    padding: 12px 18px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    background: var(--surface-subtle);
  }

  .env-line {
    font-size: 11.5px;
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
    color: var(--accent);
    font-weight: 600;
  }

  @media (max-width: 860px) {
    .explainer-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
