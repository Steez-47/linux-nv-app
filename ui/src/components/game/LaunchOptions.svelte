<script lang="ts">
  import { AlertTriangle, Check, Copy, RefreshCw, Terminal } from '@lucide/svelte'
  import { onMount, type ComponentProps } from 'svelte'
  import { api, errorMessage } from '../../lib/api'
  import { app } from '../../lib/stores/app.svelte'
  import { toasts } from '../../lib/stores/toasts.svelte'
  import type { Game, LauncherStatus, LaunchPreview } from '../../lib/types'
  import ConfirmDialog from '../ConfirmDialog.svelte'
  import LaunchEnvironment from '../LaunchEnvironment.svelte'

  let { game, preview }: { game: Game; preview: LaunchPreview | null } = $props()
  let status = $state<LauncherStatus | null>(null)
  let checking = $state(false)
  let copied = $state(false)
  let confirmation = $state<ComponentProps<typeof ConfirmDialog>['confirmation']>(null)
  const installed = $derived(game.launchWrapperInstalled)
  const steam = $derived(game.source === 'steam')

  async function check() {
    checking = true
    try {
      status = await api.launcherStatus()
    } catch (e) {
      toasts.error(errorMessage(e))
    } finally {
      checking = false
    }
  }
  onMount(check)

  function toggle() {
    const remove = installed
    confirmation = {
      title: remove ? 'Remove launch wrapper?' : 'Install launch wrapper?',
      message: remove
        ? `Remove nv-control-run from Steam launch options for ${game.name}? Your saved profile will stay in NV Control.`
        : `Add nv-control-run to Steam launch options for ${game.name}? NV Control backs up Steam’s configuration first.`,
      action: remove ? 'Remove wrapper' : 'Install wrapper',
      onconfirm: async () => {
        try {
          const updated = remove ? await api.launcherUninstall(game.id) : await api.launcherInstall(game.id)
          app.updateGame(updated)
          toasts.success(remove ? 'Launch wrapper removed' : 'Launch wrapper installed')
        } catch (e) {
          toasts.error(errorMessage(e))
        } finally {
          await check()
        }
      },
    }
  }

  async function copy() {
    if (!preview) return
    try {
      await navigator.clipboard.writeText(preview.steamLaunchOptions)
      copied = true
      setTimeout(() => (copied = false), 1600)
    } catch {
      toasts.error('Clipboard unavailable. Select the command to copy it manually.')
    }
  }
</script>

{#if steam}
  <div class="list-row">
    <div class="lbl">
      Steam launch wrapper
      <small>{installed ? 'Steam starts this game with your global settings and game overrides.' : 'Route this game through nv-control-run to apply your launch settings.'}</small>
    </div>
    <button class="btn" class:btn--danger={installed} class:btn--filled={!installed}
      disabled={checking || status?.steamRunning} onclick={toggle}>
      <Terminal size={14} />{installed ? 'Remove wrapper' : 'Install wrapper'}
    </button>
  </div>
  {#if status?.steamRunning}
    <div class="banner tone-warn">
      <AlertTriangle size={16} />
      <div>
        <strong>Steam is running</strong>
        <p>Close Steam completely before changing the wrapper, then check again.</p>
      </div>
      <button class="btn btn--sm" disabled={checking} onclick={check}>
        <RefreshCw size={13} class={checking ? 'spin' : ''} />Check again
      </button>
    </div>
  {/if}

  {#if preview}
    <section>
      <h3>Manual setup</h3>
      <p class="caption">In Steam, open this game’s Properties and paste the command into Launch Options.</p>
      <div class="command">
        <code>{preview.steamLaunchOptions}</code>
        <button class="btn btn--sm" onclick={copy}>
          {#if copied}<Check size={14} />Copied{:else}<Copy size={14} />Copy command{/if}
        </button>
      </div>
      {#if status && !status.wrapperExists}
        <p class="caption">The wrapper executable is missing. Install the wrapper before using this command.</p>
      {/if}
    </section>
  {/if}
{:else}
  <p class="note caption">Automatic wrapper setup is available for Steam games. Use these values in your launcher’s environment settings.</p>
{/if}

<section class="environment">
  <h3>Launch environment</h3>
  <p class="caption">Game overrides take priority over the global profile.</p>
  {#if preview}
    <LaunchEnvironment {preview} />
  {:else}
    <p class="caption">Launch preview unavailable.</p>
  {/if}
</section>
<ConfirmDialog bind:confirmation />

<style>
  .list-row { padding-block: 21px; }
  section, .note { padding-block: 22px; }
  .environment { border-top: 1px solid var(--hairline); }
  h3 { margin-bottom: 6px; }
  .command { display: flex; align-items: center; justify-content: space-between; gap: 14px; padding: 7px 7px 7px 14px; background: var(--rail); border-radius: 5px; margin-top: 12px; }
  .command + p { margin-top: 8px; color: var(--warning); }
</style>
