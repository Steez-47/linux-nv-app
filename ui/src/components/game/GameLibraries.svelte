<script lang="ts">
  import { Download, Package, RefreshCw, RotateCcw } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import { api, errorMessage, events } from '../../lib/api'
  import { app } from '../../lib/stores/app.svelte'
  import { toasts } from '../../lib/stores/toasts.svelte'
  import type { Game, DlssKind, DlssLibrary, DlssRelease, DownloadProgress } from '../../lib/types'
  import Select from '../Select.svelte'
  import Skeleton from '../Skeleton.svelte'

  let { game }: { game: Game } = $props()
  const gameId = $derived(game.id)
  let loading = $state(true)
  let dlssLibs = $state<DlssLibrary[]>([])
  let releasesByKind = $state<Record<DlssKind, DlssRelease[]>>({ sr: [], fg: [], rr: [] })
  let selectedVersion = $state<Record<DlssKind, string>>({ sr: '', fg: '', rr: '' })
  let downloadState = $state<DownloadProgress | null>(null)
  let busyLibKind = $state<DlssKind | null>(null)
  const platform = $derived<'windows' | 'linux'>(game?.runtime.type === 'native' ? 'linux' : 'windows')

  onMount(() => {
    const listener = events.onDlssDownload((p) => {
      if (busyLibKind === p.kind) downloadState = p.done ? null : p
    })
    void api.dlssScan(gameId).then((libs) => {
      dlssLibs = libs.filter((lib) => lib.origin !== 'ngx-updater')
      if (app.settings.checkDlssUpdates) {
        for (const kind of new Set(dlssLibs.map((l) => l.kind))) void handleRefreshReleases(kind, false)
      }
    }).catch((e) => toasts.error(errorMessage(e))).finally(() => (loading = false))
    return () => { void listener.then((stop) => stop()) }
  })

  async function handleRefreshReleases(kind: DlssKind, refresh = true) {
    try {
      const rels = await api.dlssReleases(kind, platform, refresh)
      releasesByKind = { ...releasesByKind, [kind]: rels }
      if (!rels.some((r) => r.version === selectedVersion[kind])) selectedVersion[kind] = rels[0]?.version ?? ''
      if (refresh) toasts.info(`Fetched ${rels.length} ${kind.toUpperCase()} releases`)
    } catch (e) {
      toasts.error(errorMessage(e))
    }
  }

  async function handleSwapDll(lib: DlssLibrary) {
    const ver = selectedVersion[lib.kind]
    if (!ver) return
    busyLibKind = lib.kind
    try {
      const rel = releasesByKind[lib.kind]?.find((r) => r.version === ver)
      if (rel && !rel.cached) {
        const downloaded = await api.dlssDownload(lib.kind, ver, platform)
        releasesByKind = {
          ...releasesByKind,
          [lib.kind]: releasesByKind[lib.kind].map((r) => (r.version === ver ? downloaded : r)),
        }
      }
      const swapped = await api.dlssSwap(gameId, lib.kind, ver)
      dlssLibs = dlssLibs.map((l) => (l.path === swapped.path ? swapped : l))
      const freshGame = await api.gameGet(gameId)
      game = freshGame
      app.updateGame(freshGame)
      toasts.success(`Swapped ${lib.fileName} to v${ver}`)
    } catch (e) {
      toasts.error(errorMessage(e))
    } finally {
      busyLibKind = null
      downloadState = null
    }
  }

  async function handleRestoreDll(lib: DlssLibrary) {
    busyLibKind = lib.kind
    try {
      const restored = await api.dlssRestore(gameId, lib.kind)
      dlssLibs = dlssLibs.map((l) => (l.path === restored.path ? restored : l))
      const freshGame = await api.gameGet(gameId)
      game = freshGame
      app.updateGame(freshGame)
      toasts.success(`Restored original ${lib.fileName}`)
    } catch (e) {
      toasts.error(errorMessage(e))
    } finally {
      busyLibKind = null
    }
  }
  function dlssKindTitle(kind: DlssKind): string {
    if (kind === 'sr') return 'Super Resolution (SR)'
    if (kind === 'fg') return 'Frame Generation (FG)'
    return 'Ray Reconstruction (RR)'
  }
</script>

{#if loading}
  <div class="skel-panel"><Skeleton height="90px" /></div>
{:else}
  <p class="intro caption">
    {#if game.dlss.ngxUpdaterSrVersion}NGX updater · {game.dlss.ngxUpdaterSrVersion}. {/if}
    Close the game before replacing a library. NV Control backs up the original file.
  </p>
{#if downloadState}
  {@const frac = downloadState.total ? downloadState.downloaded / downloadState.total : 0}
  <div class="dl-panel">
    <div class="progress-row">
      <div class="row">
        <span class="dl-title">
          <Download size={14} />
          <span>Downloading DLSS {downloadState.kind.toUpperCase()} v{downloadState.version}…</span>
        </span>
        <span class="mono">{Math.round(frac * 100)}%</span>
      </div>
      <div class="progress"><span style="--p: {frac}"></span></div>
    </div>
  </div>
{/if}

{#if dlssLibs.length === 0}
  <div class="empty-panel">
    <div class="empty">
      <div class="orb"><Package size={24} /></div>
      <h4>No DLSS libraries detected in install folder</h4>
      <p>No <code>nvngx_dlss*.dll</code> or <code>libnvidia-ngx-dlss.so</code> files were found inside this title’s directory.</p>
    </div>
  </div>
{:else}
  <div class="libs-list">
    {#each dlssLibs as lib (lib.kind + lib.path)}
      {@const rels = releasesByKind[lib.kind] ?? []}
      {@const picked = selectedVersion[lib.kind] ?? ''}
      {@const pickedRel = rels.find((r) => r.version === picked)}
      {@const isBusy = !!busyLibKind}
      <section class="lib-panel">
        <div class="lib-top">
          <div>
            <div class="lib-title-row">
              <h3>{dlssKindTitle(lib.kind)}</h3>
              <span class="badge tone-info mono">Installed v{lib.version ?? 'Unknown'}</span>
              {#if lib.hasBackup}
                <span class="badge mono">Original backup v{lib.backupVersion ?? 'saved'}</span>
              {/if}
            </div>
            <p class="caption mono lib-path">{lib.fileName} · {lib.path}</p>
          </div>

          <button
            type="button"
            class="btn btn--plain btn--sm"
            onclick={() => handleRefreshReleases(lib.kind)}
          >
            <RefreshCw size={14} />
            <span>Refresh versions</span>
          </button>
        </div>

        <div class="lib-actions">
          <div class="picker-col">
            <span class="label">Target release ({platform})</span>
            <Select
              options={rels.map((r) => ({
                value: r.version,
                label: `v${r.version}${r.cached ? ' (Cached)' : ''}`,
                description: r.sizeBytes ? `${(r.sizeBytes / 1e6).toFixed(1)} MB` : undefined,
              }))}
              value={picked} ariaLabel={dlssKindTitle(lib.kind)}
              disabled={isBusy || rels.length === 0}
              placeholder="No releases fetched"
              onchange={(v) => (selectedVersion = { ...selectedVersion, [lib.kind]: v })}
            />
          </div>

          <div class="row">
            <button
              type="button"
              class="btn btn--filled btn--sm"
              disabled={isBusy || !picked || picked === lib.version}
              onclick={() => handleSwapDll(lib)}
            >
              <Download size={14} />
              <span>{pickedRel?.cached ? 'Replace file' : 'Download & swap'}</span>
            </button>

            {#if lib.hasBackup}
              <button
                type="button"
                class="btn btn--secondary btn--sm"
                disabled={isBusy}
                onclick={() => handleRestoreDll(lib)}
              >
                <RotateCcw size={14} />
                <span>Restore original</span>
              </button>
            {/if}
          </div>
        </div>
      </section>
    {/each}
  </div>
{/if}
{/if}

<style>
  .intro { padding-block: 18px; }
  .lib-panel { border-top: 1px solid var(--hairline); padding-block: 20px; }
  .lib-top, .lib-actions, .lib-title-row, .dl-title, .picker-col { display: flex; align-items: center; gap: 12px; }
  .lib-top, .lib-actions { justify-content: space-between; }
  .lib-title-row, .lib-actions { flex-wrap: wrap; }
  .lib-actions { margin-top: 15px; }
  .lib-path { overflow-wrap: anywhere; margin-top: 5px; font-size: 11.5px; }
  .label { font-size: 12px; color: var(--text-2); }
</style>
