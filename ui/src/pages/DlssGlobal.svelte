<script lang="ts">
  import {
    AlertTriangle,
    ArrowRight,
    ChevronDown,
    Gauge,
    RotateCcw,
    Sparkles,
    Terminal,
    Wand2,
  } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import ControlWorkspace from '../components/ControlWorkspace.svelte'
  import Skeleton from '../components/Skeleton.svelte'
  import { api, errorMessage } from '../lib/api'
  import { app } from '../lib/stores/app.svelte'
  import { toasts } from '../lib/stores/toasts.svelte'
  import {
    GLOBAL_PROFILE_ID,
    type Control,
    type Game,
    type Json,
    type LaunchPreview,
  } from '../lib/types'

  let controls = $state<Control[]>([])
  let preview = $state<LaunchPreview | null>(null)
  let games = $state<Game[]>([])
  let loading = $state(true)
  let applyingPreset = $state<string | null>(null)
  let showEnvPreview = $state(false)

  const smoothMotionWarning = $derived(
    Boolean(controls.find((c) => c.id === 'nv.smoothMotion')?.value) &&
      Boolean(controls.find((c) => c.id === 'dlss.fg.override')?.value),
  )

  const wrappedCount = $derived(games.filter((g) => g.launchWrapperInstalled).length)

  async function load() {
    loading = true
    try {
      const [ctls, prev, gameList] = await Promise.all([
        api.profileControls(GLOBAL_PROFILE_ID),
        api.launchPreview(GLOBAL_PROFILE_ID).catch(() => null),
        api.gamesList(false).catch(() => [] as Game[]),
      ])
      controls = ctls
      preview = prev
      games = gameList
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

  async function applyStarter(kind: 'recommended' | 'latency') {
    applyingPreset = kind
    try {
      const pairs: [string, Json][] =
        kind === 'recommended'
          ? [
              ['dlss.sr.override', true],
              ['dlss.sr.preset', 'render_preset_latest'],
              ['dlss.ngxUpdater', true],
              ['nv.reflex', true],
              ['wrap.gamemode', true],
            ]
          : [
              ['dlss.sr.override', false],
              ['dlss.fg.override', false],
              ['nv.smoothMotion', false],
              ['nv.reflex', true],
              ['wrap.gamemode', true],
            ]
      for (const [id, value] of pairs) {
        const ctl = controls.find((c) => c.id === id)
        if (ctl?.available) {
          await api.profileSetControl(GLOBAL_PROFILE_ID, id, value)
        }
      }
      const [fresh, freshPreview] = await Promise.all([
        api.profileControls(GLOBAL_PROFILE_ID),
        api.launchPreview(GLOBAL_PROFILE_ID).catch(() => null),
      ])
      controls = fresh
      preview = freshPreview
      toasts.success(
        kind === 'recommended'
          ? 'Applied Recommended DLSS Transformer profile'
          : 'Applied Low-Latency profile',
      )
    } catch (e) {
      toasts.error(errorMessage(e))
    } finally {
      applyingPreset = null
    }
  }

  async function resetDefaults() {
    applyingPreset = 'reset'
    try {
      controls = await api.profileReset(GLOBAL_PROFILE_ID)
      preview = await api.launchPreview(GLOBAL_PROFILE_ID).catch(() => null)
      toasts.success('Global profile reset to stock defaults')
    } catch (e) {
      toasts.error(errorMessage(e))
    } finally {
      applyingPreset = null
    }
  }
</script>

<div class="gp-page page-enter">
  <div class="page-header">
    <div>
      <h1 class="page-title">Global Profile</h1>
      <p class="page-subtitle">
        Default DLSS, latency, and Proton settings inherited by every wrapped game unless customized per title.
      </p>
    </div>

    <div class="row">
      <button
        type="button"
        class="btn btn--glass btn--sm pressable"
        disabled={applyingPreset !== null}
        onclick={resetDefaults}
      >
        <RotateCcw size={14} />
        <span>Reset to stock</span>
      </button>
    </div>
  </div>

  <!-- How Global Profile reaches games -->
  <div class="coverage-strip glass">
    <div class="cov-left">
      <span class="cov-ico"><Terminal size={15} /></span>
      <div class="cov-text">
        <strong>
          {#if games.length === 0}
            Install the launch wrapper on Steam games to apply these settings
          {:else if wrappedCount === 0}
            No games wrapped yet (0 of {games.length})
          {:else}
            Reaching {wrappedCount} of {games.length} installed game{games.length === 1 ? '' : 's'}
          {/if}
        </strong>
        <p class="caption">
          Games launched through <code class="mono">nv-control-run %command%</code> automatically inherit everything configured below.
        </p>
      </div>
    </div>

    <button
      type="button"
      class="btn btn--glass btn--sm pressable"
      onclick={() => app.navigate('games')}
    >
      <span>Manage games</span>
      <ArrowRight size={13} />
    </button>
  </div>

  <!-- Quick Starter Presets -->
  <section class="starters" aria-label="Quick starting presets">
    <button
      type="button"
      class="glass starter-card pressable"
      disabled={applyingPreset !== null}
      onclick={() => applyStarter('recommended')}
    >
      <div class="st-head">
        <span class="st-ico"><Wand2 size={15} /></span>
        <strong>Recommended (DLSS 4.5 Transformer)</strong>
        <span class="badge tone-info st-badge">
          {applyingPreset === 'recommended' ? 'Applying…' : 'Apply'}
        </span>
      </div>
      <p class="caption">
        Upgrades DLSS Super Resolution to the latest Transformer model, turns on NGX Auto-Updater, Reflex, and GameMode.
      </p>
    </button>

    <button
      type="button"
      class="glass starter-card pressable"
      disabled={applyingPreset !== null}
      onclick={() => applyStarter('latency')}
    >
      <div class="st-head">
        <span class="st-ico"><Gauge size={15} /></span>
        <strong>Low-Latency Stock Upscaling</strong>
        <span class="badge st-badge">
          {applyingPreset === 'latency' ? 'Applying…' : 'Apply'}
        </span>
      </div>
      <p class="caption">
        Enables NVIDIA Reflex and Feral GameMode while leaving DLSS & Frame Generation up to each game.
      </p>
    </button>
  </section>

  {#if smoothMotionWarning}
    <div class="banner tone-warn">
      <AlertTriangle size={18} />
      <div>
        <strong>Frame-generation conflict</strong>
        <p>
          Smooth Motion and DLSS Frame Generation are both enabled globally — turn one off so they don’t fight over frame pacing.
        </p>
      </div>
    </div>
  {/if}

  {#if loading}
    <div class="glass skel-panel">
      <Skeleton height="36px" />
      <Skeleton height="120px" />
      <Skeleton height="120px" />
    </div>
  {:else}
    <ControlWorkspace
      {controls}
      domain="profile"
      timingHint="Applied when each wrapped game launches"
      onchange={handleChange}
    />
  {/if}

  <!-- Effective Launch Environment Inspector -->
  {#if preview}
    <section class="glass env-acc">
      <button
        type="button"
        class="acc-head"
        aria-expanded={showEnvPreview}
        onclick={() => (showEnvPreview = !showEnvPreview)}
      >
        <Sparkles size={15} />
        <span>Inspect exported environment variables</span>
        <span class="badge mono">{preview.env.length} vars</span>
        {#each preview.wrappers as w}
          <span class="badge tone-info mono">{w}</span>
        {/each}
        <span class="env-chev" aria-hidden="true"><ChevronDown size={15} /></span>
      </button>

      {#if showEnvPreview}
        <div class="env-body">
          {#if preview.env.length === 0 && preview.wrappers.length === 0}
            <p class="caption">No global overrides are currently exported.</p>
          {:else}
            {#each preview.env as item (item.key)}
              <div class="env-line mono">
                <span class="k selectable">{item.key}</span>
                <span class="eq">=</span>
                <span class="v selectable">{item.value}</span>
                {#if item.sourceControl}
                  <span class="src">← {item.sourceControl}</span>
                {/if}
              </div>
            {/each}
          {/if}
        </div>
      {/if}
    </section>
  {/if}
</div>

<style>
  .gp-page {
    display: grid;
    gap: var(--s-4);
  }

  .coverage-strip {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-4);
    flex-wrap: wrap;
    padding: var(--s-3) var(--s-4);
    border-radius: var(--r-lg);
  }

  .cov-left {
    display: flex;
    align-items: center;
    gap: var(--s-3);
    min-width: 0;
  }

  .cov-ico {
    width: 32px;
    height: 32px;
    border-radius: var(--r-sm);
    display: inline-grid;
    place-items: center;
    background: var(--accent-soft);
    color: var(--accent-text);
    flex: none;
  }

  .cov-text {
    display: grid;
    gap: 2px;
  }

  .cov-text strong {
    font-size: var(--t-callout);
    color: var(--text-1);
  }

  .starters {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--s-3);
  }

  .starter-card {
    padding: var(--s-4);
    border-radius: var(--r-lg);
    display: grid;
    gap: 6px;
    text-align: left;
    color: inherit;
    transition: transform var(--dur-1) var(--spring), box-shadow var(--dur-1) var(--ease-out);
  }

  .starter-card:hover:not(:disabled) {
    transform: translateY(-2px);
    box-shadow: var(--shadow-3), inset 0 0 0 var(--stroke-w) var(--glass-rim);
  }

  .st-head {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .st-ico {
    width: 26px;
    height: 26px;
    border-radius: var(--r-xs);
    display: inline-grid;
    place-items: center;
    background: var(--fill-2);
    color: var(--accent-text);
    flex: none;
  }

  .st-head strong {
    font-size: var(--t-callout);
    color: var(--text-1);
    flex: 1;
  }

  .st-badge {
    height: 22px;
    padding: 0 9px;
    font-size: 11px;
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
    align-items: baseline;
    flex-wrap: wrap;
    gap: 4px;
  }

  .env-line .k {
    color: var(--text-1);
  }

  .env-line .eq {
    color: var(--text-3);
  }

  .env-line .v {
    color: var(--accent-text);
    font-weight: 600;
  }

  .env-line .src {
    margin-left: auto;
    font-size: 11px;
    color: var(--text-3);
  }

  @media (max-width: 780px) {
    .starters {
      grid-template-columns: 1fr;
    }
  }
</style>
