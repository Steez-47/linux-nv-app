<script lang="ts">
  import { CheckCircle2, Download, ExternalLink, RefreshCw, RotateCw } from '@lucide/svelte'
  import { app } from '../lib/stores/app.svelte'
  import { updates } from '../lib/stores/updates.svelte'
  import Toggle from './Toggle.svelte'

  const lastCheck = $derived(updates.lastCheck?.toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' }))
  const progress = $derived(updates.total ? Math.min(100, updates.received / updates.total * 100) : undefined)
  const megabytes = (bytes: number) => (bytes / 1_048_576).toFixed(1) + ' MiB'
</script>

<div class="identity">
  <img src="/favicon.svg" alt="" width="48" height="48" />
  <div>
    <h3>NV Control</h3>
    <p class="caption selectable">Version {updates.version}{#if updates.format} · {updates.format}{/if}</p>
  </div>
  <button class="btn btn--sm" onclick={() => updates.openReleases()}>
    GitHub Releases <ExternalLink size={14} />
  </button>
</div>

<section aria-label="App updates">
  <div role="status">
    {#if !updates.initialized}
      Loading update settings…
    {:else if !updates.format}
      <strong>Development build</strong>
      <p class="caption">Install the AppImage, DEB or RPM from GitHub Releases to receive in-app updates.</p>
    {:else if updates.phase === 'installed'}
      <strong class="success"><CheckCircle2 size={17} /> Version {updates.installedVersion} installed</strong>
      <p class="caption">Restart NV Control to use the new version.</p>
    {:else if updates.phase === 'checking'}
      <strong>Checking for updates…</strong>
    {:else if updates.phase === 'downloading'}
      <strong>Downloading version {updates.release?.version}</strong>
    {:else if updates.phase === 'installing'}
      <strong>Verifying and installing the update…</strong>
      <p class="caption">Keep NV Control running until installation finishes.</p>
    {:else if updates.release}
      <strong>Version {updates.release.version} is available</strong>
      {#if updates.release.body}
        <p class="notes selectable">{updates.release.body}</p>
      {/if}
      <p class="caption">NV Control verifies the download before installing it.{#if updates.format !== 'AppImage'} Linux may ask for administrator approval.{/if}</p>
    {:else if updates.phase === 'current'}
      <strong class="success"><CheckCircle2 size={17} /> NV Control is up to date</strong>
    {:else}
      <strong>Stable releases</strong>
      <p class="caption">Check GitHub for a newer version of NV Control.</p>
    {/if}
  </div>

  {#if updates.phase === 'downloading'}
    <progress max="100" value={progress} aria-label="Update download"></progress>
    <p class="caption tabular">{megabytes(updates.received)}{#if updates.total} of {megabytes(updates.total)}{/if}</p>
  {/if}
  {#if updates.error}
    <p role="alert" class="selectable">{updates.error}</p>
  {/if}
  {#if updates.format}
    <div class="actions">
      {#if updates.phase === 'installed'}
        <button class="btn btn--filled" onclick={() => updates.restart()}>
          <RotateCw size={15} /> Restart NV Control
        </button>
      {:else if updates.release && !updates.busy}
        <button class="btn btn--filled" onclick={() => updates.install()}>
          <Download size={15} /> Download and install
        </button>
        <button class="btn" onclick={() => updates.checkNow()}>Check again</button>
      {:else if !updates.release}
        <button class="btn btn--secondary" disabled={updates.busy} onclick={() => updates.checkNow()}>
          <RefreshCw size={14} /> Check for updates
        </button>
        {#if lastCheck}<small class="caption">Last checked {lastCheck}</small>{/if}
      {/if}
    </div>
  {/if}
</section>

<div class="list-row">
  <span class="lbl">
    Check for updates on startup
    <small>Show available releases in the sidebar. Downloads start only when you choose to install.</small>
  </span>
  <Toggle
    checked={app.settings.checkAppUpdates}
    ariaLabel="Check for updates on startup"
    onchange={(enabled) => app.updateSettings({ checkAppUpdates: enabled }, true)}
  />
</div>

<style>
  .identity, .actions, strong { display: flex; align-items: center; gap: 9px; }
  .identity { gap: 13px; padding-bottom: 22px; }
  .identity .btn { margin-left: auto; }
  h3 { font-size: 18px; margin-bottom: 3px; }
  section { border-block: 1px solid var(--hairline); padding: 24px 0; }
  strong { font-size: 15px; }
  .success :global(svg) { color: var(--success); }
  p { margin-top: 6px; }
  .notes { line-height: 1.55; white-space: pre-line; margin: 12px 0; }
  [role="alert"] { color: var(--danger); margin-top: 12px; }
  .actions:not(:empty) { margin-top: 18px; gap: 14px; flex-wrap: wrap; }
  progress { display: block; margin-top: 14px; width: 100%; height: 6px; accent-color: var(--accent); }
  .list-row { padding-top: 20px; }
</style>
