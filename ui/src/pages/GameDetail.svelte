<script lang="ts">
  import {
    AlertTriangle,
    ArrowLeft,
    Check,
    ChevronDown,
    Copy,
    Download,
    FileCode2,
    Package,
    RefreshCw,
    RotateCcw,
    Save,
    Sparkles,
    Terminal,
    Trash2,
  } from '@lucide/svelte'
  import { onDestroy, onMount } from 'svelte'
  import ControlRenderer from '../components/ControlRenderer.svelte'
  import GlassSelect from '../components/GlassSelect.svelte'
  import Skeleton from '../components/Skeleton.svelte'
  import { api, errorMessage, events, imageSrc } from '../lib/api'
  import { toasts } from '../lib/stores/toasts.svelte'
  import type {
    ConfigEdit,
    ConfigEntry,
    ConfigFile,
    Control,
    DlssKind,
    DlssLibrary,
    DlssRelease,
    DownloadProgress,
    Game,
    Json,
    LaunchPreview,
    LauncherStatus,
  } from '../lib/types'

  type TabId = 'overrides' | 'libraries' | 'settings' | 'launch'

  interface Props {
    gameId: string
    onback: () => void
    onupdated?: (game: Game) => void
  }

  let { gameId, onback, onupdated }: Props = $props()

  const TABS: { value: TabId; label: string }[] = [
    { value: 'overrides', label: 'DLSS & Overrides' },
    { value: 'libraries', label: 'DLSS Libraries' },
    { value: 'settings', label: 'Game Settings' },
    { value: 'launch', label: 'Launch' },
  ]

  let tab = $state<TabId>('overrides')
  let tabEls = $state<(HTMLButtonElement | null)[]>([])
  let inkLeft = $state(0)
  let inkWidth = $state(0)

  let game = $state<Game | null>(null)
  let loading = $state(true)
  let coverFailed = $state(false)

  let profileControls = $state<Control[]>([])
  let dlssLibs = $state<DlssLibrary[]>([])
  let releasesByKind = $state<Record<DlssKind, DlssRelease[]>>({ sr: [], fg: [], rr: [] })
  let selectedVersion = $state<Record<DlssKind, string>>({ sr: '', fg: '', rr: '' })
  let downloadState = $state<DownloadProgress | null>(null)
  let busyLibKind = $state<DlssKind | null>(null)

  let curatedControls = $state<Control[]>([])
  let presets = $state<string[]>([])
  let configFiles = $state<ConfigFile[]>([])
  let showAllConfigs = $state(false)
  let activeFileId = $state<string | null>(null)
  let configEntries = $state<ConfigEntry[]>([])
  let configDrafts = $state<Record<string, string>>({})
  let configFilter = $state('')
  let loadingEntries = $state(false)
  let savingConfig = $state(false)

  let launchPreview = $state<LaunchPreview | null>(null)
  let launcherStatus = $state<LauncherStatus | null>(null)
  let copiedLaunch = $state(false)
  let busyLauncher = $state(false)

  let unlistenDlss: (() => void) | null = null

  const activeTabIdx = $derived(Math.max(0, TABS.findIndex((t) => t.value === tab)))
  const platform = $derived<'windows' | 'linux'>(game?.runtime.type === 'native' ? 'linux' : 'windows')
  const smoothMotionWarning = $derived(
    Boolean(profileControls.find((c) => c.id === 'nv.smoothMotion')?.value) &&
      Boolean(profileControls.find((c) => c.id === 'dlss.fg.override')?.value),
  )

  $effect(() => {
    void activeTabIdx
    void loading
    requestAnimationFrame(() => {
      const btn = tabEls[activeTabIdx]
      if (btn) {
        inkLeft = btn.offsetLeft
        inkWidth = btn.offsetWidth
      }
    })
  })

  async function loadAll() {
    loading = true
    try {
      const [g, prof, libs, curated, gamePresets, files, preview, lStatus] = await Promise.all([
        api.gameGet(gameId),
        api.profileControls(gameId),
        api.dlssScan(gameId).catch(() => []),
        api.gameSettings(gameId).catch(() => []),
        api.gamePresets(gameId).catch(() => []),
        api.gameConfigFiles(gameId).catch(() => []),
        api.launchPreview(gameId).catch(() => null),
        api.launcherStatus().catch(() => null),
      ])
      game = g
      profileControls = prof
      dlssLibs = libs
      curatedControls = curated
      presets = gamePresets
      configFiles = files
      launchPreview = preview
      launcherStatus = lStatus

      const plat: 'windows' | 'linux' = g.runtime.type === 'native' ? 'linux' : 'windows'
      const kinds = [...new Set(libs.map((l) => l.kind))]
      await Promise.all(
        kinds.map(async (k) => {
          try {
            const rels = await api.dlssReleases(k, plat, false)
            releasesByKind = { ...releasesByKind, [k]: rels }
            if (rels.length > 0 && !selectedVersion[k]) {
              selectedVersion = { ...selectedVersion, [k]: rels[0].version }
            }
          } catch {
            // ignore
          }
        }),
      )
    } catch (e) {
      toasts.error(errorMessage(e))
    } finally {
      loading = false
    }
  }

  onMount(async () => {
    await loadAll()
    unlistenDlss = await events.onDlssDownload((p) => {
      downloadState = p.done ? null : p
      if (p.error) toasts.error(`DLSS download failed: ${p.error}`)
    })
  })

  onDestroy(() => {
    unlistenDlss?.()
  })

  async function refreshPreview() {
    try {
      launchPreview = await api.launchPreview(gameId)
    } catch {
      // ignore
    }
  }

  async function handleProfileChange(control: Control, value: Json) {
    const prev = profileControls
    profileControls = profileControls.map((c) =>
      c.id === control.id ? { ...c, value, inherited: value === null } : c,
    )
    try {
      await api.profileSetControl(gameId, control.id, value)
      const [fresh, freshGame] = await Promise.all([api.profileControls(gameId), api.gameGet(gameId)])
      profileControls = fresh
      game = freshGame
      onupdated?.(freshGame)
      await refreshPreview()
    } catch (e) {
      profileControls = prev
      toasts.error(errorMessage(e))
    }
  }

  async function handleResetProfile() {
    try {
      profileControls = await api.profileReset(gameId)
      const freshGame = await api.gameGet(gameId)
      game = freshGame
      onupdated?.(freshGame)
      await refreshPreview()
      toasts.success('Game profile reset to inherit Global defaults')
    } catch (e) {
      toasts.error(errorMessage(e))
    }
  }

  async function handleRefreshReleases(kind: DlssKind) {
    try {
      const rels = await api.dlssReleases(kind, platform, true)
      releasesByKind = { ...releasesByKind, [kind]: rels }
      toasts.info(`Fetched ${rels.length} ${kind.toUpperCase()} releases`)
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
      dlssLibs = dlssLibs.map((l) => (l.kind === lib.kind ? swapped : l))
      const freshGame = await api.gameGet(gameId)
      game = freshGame
      onupdated?.(freshGame)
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
      dlssLibs = dlssLibs.map((l) => (l.kind === lib.kind ? restored : l))
      const freshGame = await api.gameGet(gameId)
      game = freshGame
      onupdated?.(freshGame)
      toasts.success(`Restored original ${lib.fileName}`)
    } catch (e) {
      toasts.error(errorMessage(e))
    } finally {
      busyLibKind = null
    }
  }

  async function handleCuratedChange(control: Control, value: Json) {
    const prev = curatedControls
    curatedControls = curatedControls.map((c) => (c.id === control.id ? { ...c, value } : c))
    try {
      const updated = await api.gameSetSetting(gameId, control.id, value)
      if (updated) curatedControls = curatedControls.map((c) => (c.id === control.id ? updated : c))
      toasts.success(`Saved ${control.label}`)
    } catch (e) {
      curatedControls = prev
      toasts.error(errorMessage(e))
    }
  }

  async function handleApplyPreset(preset: string) {
    try {
      curatedControls = await api.gameApplyPreset(gameId, preset)
      toasts.success(`Applied "${preset}" preset`)
    } catch (e) {
      toasts.error(errorMessage(e))
    }
  }

  async function openConfigFile(fileId: string) {
    if (activeFileId === fileId) {
      activeFileId = null
      return
    }
    activeFileId = fileId
    loadingEntries = true
    configDrafts = {}
    try {
      configEntries = await api.configRead(gameId, fileId)
    } catch (e) {
      toasts.error(errorMessage(e))
    } finally {
      loadingEntries = false
    }
  }

  function entryKey(e: ConfigEntry) {
    return `${e.section}::${e.key}`
  }

  const dirtyEdits = $derived.by<ConfigEdit[]>(() => {
    const out: ConfigEdit[] = []
    for (const e of configEntries) {
      const k = entryKey(e)
      if (k in configDrafts && configDrafts[k] !== e.value) {
        out.push({ section: e.section, key: e.key, value: configDrafts[k] })
      }
    }
    return out
  })

  const filteredConfigEntries = $derived.by(() => {
    const q = configFilter.trim().toLowerCase()
    if (!q) return configEntries
    return configEntries.filter(
      (e) =>
        e.key.toLowerCase().includes(q) ||
        e.section.toLowerCase().includes(q) ||
        e.value.toLowerCase().includes(q),
    )
  })

  async function handleSaveConfig() {
    if (!activeFileId || dirtyEdits.length === 0) return
    savingConfig = true
    try {
      configEntries = await api.configWrite(gameId, activeFileId, dirtyEdits)
      configDrafts = {}
      configFiles = await api.gameConfigFiles(gameId)
      toasts.success(`Saved ${dirtyEdits.length} config change${dirtyEdits.length > 1 ? 's' : ''}`)
    } catch (e) {
      toasts.error(errorMessage(e))
    } finally {
      savingConfig = false
    }
  }

  async function handleRestoreConfig(fileId: string) {
    try {
      configEntries = await api.configRestore(gameId, fileId)
      configDrafts = {}
      toasts.success('Restored config file from backup')
    } catch (e) {
      toasts.error(errorMessage(e))
    }
  }

  async function handleLauncherToggle(install: boolean) {
    busyLauncher = true
    try {
      const updated = install ? await api.launcherInstall(gameId) : await api.launcherUninstall(gameId)
      game = updated
      onupdated?.(updated)
      toasts.success(install ? 'Launch wrapper installed in Steam' : 'Launch wrapper removed')
    } catch (e) {
      toasts.error(errorMessage(e))
    } finally {
      busyLauncher = false
    }
  }

  async function copySteamLaunchOptions() {
    if (!launchPreview) return
    try {
      await navigator.clipboard.writeText(launchPreview.steamLaunchOptions)
      copiedLaunch = true
      toasts.success('Copied Steam launch options')
      setTimeout(() => (copiedLaunch = false), 1800)
    } catch {
      toasts.error('Clipboard unavailable')
    }
  }

  function dlssKindTitle(kind: DlssKind): string {
    if (kind === 'sr') return 'Super Resolution (SR)'
    if (kind === 'fg') return 'Frame Generation (FG)'
    return 'Ray Reconstruction (RR)'
  }

  const overrideCount = $derived(profileControls.filter((c) => c.available && !c.inherited).length)
</script>

<div class="detail-page page-enter">
  <div class="top-nav">
    <button type="button" class="btn btn--plain btn--sm pressable" onclick={onback}>
      <ArrowLeft size={15} />
      <span>Games</span>
    </button>
  </div>

  {#if loading || !game}
    <div class="glass skel-panel">
      <Skeleton width="260px" height="24px" />
      <Skeleton width="100%" height="90px" />
    </div>
  {:else}
    <!-- Calm Game Header -->
    <header class="game-head">
      <div class="thumb">
        {#if game.coverUrl && !coverFailed}
          <img src={imageSrc(game.coverUrl)} alt={game.name} onerror={() => (coverFailed = true)} />
        {:else}
          <div class="thumb-fallback">{game.name.slice(0, 2).toUpperCase()}</div>
        {/if}
      </div>

      <div class="head-meta">
        <h1>{game.name}</h1>
        <p class="caption mono head-specs">
          <span>
            {game.runtime.type === 'native'
              ? 'Native Linux'
              : game.runtime.type === 'proton'
                ? (game.runtime.version ?? 'Proton')
                : 'Wine'}
          </span>
          {#if game.appId}<span class="dot">·</span><span>AppID {game.appId}</span>{/if}
          {#if game.launchWrapperInstalled}<span class="dot">·</span><span class="accent-txt">Wrapper active</span>{/if}
          {#if game.dlss.ngxUpdaterSrVersion}<span class="dot">·</span><span>NGX {game.dlss.ngxUpdaterSrVersion}</span>{/if}
        </p>
        <p class="caption mono path-line" title={game.installDir}>{game.installDir}</p>
      </div>
    </header>

    <!-- STZ 4.3.01 · Underline tabs with sliding ink -->
    <div class="tabs">
      <div class="tablist" role="tablist" aria-label="Game sections">
        {#each TABS as t, idx (t.value)}
          <button
            bind:this={tabEls[idx]}
            type="button"
            role="tab"
            aria-selected={tab === t.value}
            onclick={() => (tab = t.value)}
          >
            {t.label}
          </button>
        {/each}
        <span
          class="tab-ink"
          style="width: {inkWidth}px; transform: translateX({inkLeft}px)"
          aria-hidden="true"
        ></span>
      </div>
    </div>

    <!-- TAB 1: DLSS & Overrides -->
    {#if tab === 'overrides'}
      <div class="tab-panel page-enter">
        <div class="banner tone-info ov-banner">
          <Sparkles size={16} />
          <div class="ov-banner-text">
            <strong>{overrideCount > 0 ? `${overrideCount} per-game override${overrideCount > 1 ? 's' : ''} active` : 'Inheriting Global defaults'}</strong>
            <p>
              {overrideCount > 0
                ? 'Unmodified controls continue to inherit from your Global DLSS Profile.'
                : 'Edit any control below to override it specifically for this title.'}
            </p>
          </div>
          {#if overrideCount > 0}
            <button type="button" class="btn btn--glass btn--sm pressable" onclick={handleResetProfile}>
              <RotateCcw size={13} />
              <span>Reset all</span>
            </button>
          {/if}
        </div>

        {#if smoothMotionWarning}
          <div class="banner tone-warn">
            <AlertTriangle size={16} />
            <div>
              <strong>Frame-generation conflict</strong>
              <p>Smooth Motion and DLSS Frame Generation are both enabled — disable one to avoid frame-pacing issues.</p>
            </div>
          </div>
        {/if}

        <ControlRenderer
          controls={profileControls}
          inheritable={true}
          onchange={handleProfileChange}
          onresetInherit={(c) => handleProfileChange(c, null)}
        />
      </div>

    <!-- TAB 2: DLSS Libraries -->
    {:else if tab === 'libraries'}
      <div class="tab-panel page-enter">
        {#if game.dlss.ngxUpdaterSrVersion}
          <div class="banner tone-info ov-banner">
            <Sparkles size={16} />
            <div class="ov-banner-text">
              <strong>NGX Auto-Updater active</strong>
              <p>Proton prefix is using driver-managed DLSS SR <span class="mono">{game.dlss.ngxUpdaterSrVersion}</span>.</p>
            </div>
            <span class="badge mono">PROTON_ENABLE_NGX_UPDATER</span>
          </div>
        {/if}

        {#if downloadState}
          {@const frac = downloadState.total ? downloadState.downloaded / downloadState.total : 0}
          <div class="glass dl-panel">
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
          <div class="glass empty-panel">
            <div class="empty">
              <div class="orb"><Package size={24} /></div>
              <h4>No DLSS libraries detected</h4>
              <p>No <code>nvngx_dlss*.dll</code> or <code>libnvidia-ngx-dlss.so</code> files were found inside this game's installation folder.</p>
            </div>
          </div>
        {:else}
          <div class="libs-list">
            {#each dlssLibs as lib (lib.kind + lib.path)}
              {@const rels = releasesByKind[lib.kind] ?? []}
              {@const picked = selectedVersion[lib.kind] ?? ''}
              {@const pickedRel = rels.find((r) => r.version === picked)}
              {@const isBusy = busyLibKind === lib.kind}
              <section class="glass lib-panel">
                <div class="lib-top">
                  <div>
                    <div class="lib-title-row">
                      <h3>{dlssKindTitle(lib.kind)}</h3>
                      <span class="badge tone-info mono">{lib.version ?? 'Unknown'}</span>
                      {#if lib.hasBackup}
                        <span class="badge mono">Backup {lib.backupVersion ?? 'saved'}</span>
                      {/if}
                    </div>
                    <p class="caption mono lib-path">{lib.fileName} · {lib.path}</p>
                  </div>

                  <button
                    type="button"
                    class="btn btn--plain btn--sm pressable"
                    onclick={() => handleRefreshReleases(lib.kind)}
                  >
                    <RefreshCw size={14} />
                    <span>Refresh</span>
                  </button>
                </div>

                <div class="lib-actions">
                  <div class="picker-col">
                    <span class="label">Target release ({platform})</span>
                    <GlassSelect
                      options={rels.map((r) => ({
                        value: r.version,
                        label: `v${r.version}${r.cached ? ' (Cached)' : ''}`,
                        description: r.sizeBytes ? `${(r.sizeBytes / 1e6).toFixed(1)} MB` : undefined,
                      }))}
                      value={picked}
                      disabled={isBusy || rels.length === 0}
                      placeholder="No releases fetched"
                      onchange={(v) => (selectedVersion = { ...selectedVersion, [lib.kind]: v })}
                    />
                  </div>

                  <div class="row">
                    <button
                      type="button"
                      class="btn btn--filled btn--sm pressable"
                      disabled={isBusy || !picked || picked === lib.version}
                      onclick={() => handleSwapDll(lib)}
                    >
                      <Download size={14} />
                      <span>{pickedRel?.cached ? 'Swap DLL' : 'Download & swap'}</span>
                    </button>

                    {#if lib.hasBackup}
                      <button
                        type="button"
                        class="btn btn--glass btn--sm pressable"
                        disabled={isBusy}
                        onclick={() => handleRestoreDll(lib)}
                      >
                        <RotateCcw size={14} />
                        <span>Restore backup</span>
                      </button>
                    {/if}
                  </div>
                </div>
              </section>
            {/each}
          </div>
        {/if}
      </div>

    <!-- TAB 3: Game Settings -->
    {:else if tab === 'settings'}
      <div class="tab-panel page-enter">
        {#if presets.length > 0}
          <div class="preset-bar">
            <span class="caption">Quality presets</span>
            <div class="row">
              {#each presets as p}
                <button type="button" class="btn btn--glass btn--sm pressable" onclick={() => handleApplyPreset(p)}>
                  {p.charAt(0).toUpperCase() + p.slice(1)}
                </button>
              {/each}
            </div>
          </div>
        {/if}

        {#if curatedControls.length > 0}
          <ControlRenderer controls={curatedControls} onchange={handleCuratedChange} />
        {:else}
          <div class="banner tone-info">
            <FileCode2 size={16} />
            <div>
              <strong>No curated profile yet</strong>
              <p>Inspect and edit discovered configuration files directly below.</p>
            </div>
          </div>
        {/if}

        <section class="glass configs-panel">
          <button
            type="button"
            class="acc-head"
            aria-expanded={showAllConfigs}
            onclick={() => (showAllConfigs = !showAllConfigs)}
          >
            <FileCode2 size={15} />
            <span>All config files</span>
            <span class="badge mono">{configFiles.length}</span>
            <span class="acc-chev" aria-hidden="true"><ChevronDown size={15} /></span>
          </button>

          {#if showAllConfigs}
            <div class="configs-body">
              {#if configFiles.length === 0}
                <p class="caption">No config files discovered for this game.</p>
              {:else}
                <div class="list">
                  {#each configFiles as file (file.id)}
                    {@const isOpen = activeFileId === file.id}
                    <div class="file-entry">
                      <button type="button" class="list-row file-btn" onclick={() => openConfigFile(file.id)}>
                        <span class="badge mono">{file.format.toUpperCase()}</span>
                        <span class="lbl mono file-path">{file.displayPath}</span>
                        {#if file.hasBackup}
                          <span class="badge tone-info">Backup</span>
                        {/if}
                        <span class="val mono">{(file.sizeBytes / 1024).toFixed(1)} KB</span>
                      </button>

                      {#if isOpen}
                        <div class="editor-panel">
                          <div class="editor-toolbar">
                            <input
                              type="search"
                              class="input input--plain editor-search"
                              placeholder="Filter keys or sections…"
                              bind:value={configFilter}
                            />
                            <div class="row">
                              {#if file.hasBackup}
                                <button
                                  type="button"
                                  class="btn btn--glass btn--sm pressable"
                                  onclick={() => handleRestoreConfig(file.id)}
                                >
                                  <RotateCcw size={13} />
                                  <span>Restore backup</span>
                                </button>
                              {/if}
                              <button
                                type="button"
                                class="btn btn--filled btn--sm pressable"
                                disabled={dirtyEdits.length === 0 || savingConfig}
                                onclick={handleSaveConfig}
                              >
                                <Save size={13} />
                                <span>Save{dirtyEdits.length > 0 ? ` (${dirtyEdits.length})` : ''}</span>
                              </button>
                            </div>
                          </div>

                          {#if loadingEntries}
                            <div style="padding: 8px"><Skeleton height="80px" /></div>
                          {:else}
                            <div class="table-wrap">
                              <table class="tbl kv-tbl">
                                <thead>
                                  <tr>
                                    <th>Section</th>
                                    <th>Key</th>
                                    <th>Value</th>
                                  </tr>
                                </thead>
                                <tbody>
                                  {#each filteredConfigEntries as entry (entryKey(entry))}
                                    {@const k = entryKey(entry)}
                                    {@const val = k in configDrafts ? configDrafts[k] : entry.value}
                                    {@const isDirty = k in configDrafts && configDrafts[k] !== entry.value}
                                    <tr class:is-dirty={isDirty}>
                                      <td class="mono faint">[{entry.section}]</td>
                                      <td class="mono">{entry.key}</td>
                                      <td>
                                        <input
                                          type="text"
                                          class="input input--plain kv-input mono"
                                          value={val}
                                          oninput={(e) => {
                                            configDrafts = {
                                              ...configDrafts,
                                              [k]: (e.currentTarget as HTMLInputElement).value,
                                            }
                                          }}
                                        />
                                      </td>
                                    </tr>
                                  {/each}
                                </tbody>
                              </table>
                            </div>
                          {/if}
                        </div>
                      {/if}
                    </div>
                  {/each}
                </div>
              {/if}
            </div>
          {/if}
        </section>
      </div>

    <!-- TAB 4: Launch -->
    {:else if tab === 'launch'}
      <div class="tab-panel page-enter">
        <section class="glass launch-panel">
          <div class="launch-head">
            <div>
              <h3>Steam launch wrapper</h3>
              <p class="caption launch-desc">
                Routes launch through <code class="mono">{launcherStatus?.wrapperPath ?? 'nv-control-run'}</code> to inject merged global and per-game DLSS overrides.
              </p>
            </div>

            <div>
              {#if game.launchWrapperInstalled}
                <button
                  type="button"
                  class="btn btn--danger-soft btn--sm pressable"
                  disabled={busyLauncher}
                  onclick={() => handleLauncherToggle(false)}
                >
                  <Trash2 size={14} />
                  <span>Uninstall wrapper</span>
                </button>
              {:else}
                <button
                  type="button"
                  class="btn btn--filled btn--sm pressable"
                  disabled={busyLauncher}
                  onclick={() => handleLauncherToggle(true)}
                >
                  <Terminal size={14} />
                  <span>Install launch wrapper</span>
                </button>
              {/if}
            </div>
          </div>

          {#if launcherStatus?.steamRunning}
            <div class="banner tone-warn">
              <AlertTriangle size={16} />
              <div>
                <strong>Steam is currently running</strong>
                <p>Close Steam before installing or removing the wrapper automatically, or copy the launch options below manually.</p>
              </div>
            </div>
          {/if}

          {#if launchPreview}
            <div class="copy-box">
              <span class="label">Manual Steam launch options</span>
              <div class="copy-row">
                <code class="mono selectable">{launchPreview.steamLaunchOptions}</code>
                <button type="button" class="btn btn--glass btn--sm pressable" onclick={copySteamLaunchOptions}>
                  {#if copiedLaunch}
                    <Check size={13} />
                    <span>Copied</span>
                  {:else}
                    <Copy size={13} />
                    <span>Copy</span>
                  {/if}
                </button>
              </div>
            </div>
          {/if}
        </section>

        {#if launchPreview}
          <section class="glass launch-panel">
            <div class="env-head">
              <h3>Effective launch environment</h3>
              <div class="row">
                {#each launchPreview.wrappers as w}
                  <span class="badge tone-info mono">{w}</span>
                {/each}
                <span class="badge mono">{launchPreview.env.length} vars</span>
              </div>
            </div>

            {#if launchPreview.env.length === 0}
              <p class="caption">No environment overrides will be exported for this game.</p>
            {:else}
              <div class="table-wrap">
                <table class="tbl">
                  <thead>
                    <tr>
                      <th>Variable</th>
                      <th>Value</th>
                      <th class="num">Source</th>
                    </tr>
                  </thead>
                  <tbody>
                    {#each launchPreview.env as item (item.key)}
                      <tr>
                        <td class="mono selectable">{item.key}</td>
                        <td class="mono selectable env-v">{item.value}</td>
                        <td class="num mono faint">{item.sourceControl ?? 'custom'}</td>
                      </tr>
                    {/each}
                  </tbody>
                </table>
              </div>
            {/if}
          </section>
        {/if}
      </div>
    {/if}
  {/if}
</div>

<style>
  .detail-page {
    max-width: 860px;
    margin: 0 auto;
    display: grid;
    gap: var(--s-4);
  }

  .top-nav {
    display: flex;
    align-items: center;
  }

  .skel-panel {
    padding: var(--s-5);
    display: grid;
    gap: var(--s-3);
    border-radius: var(--r-xl);
  }

  .game-head {
    display: flex;
    align-items: center;
    gap: var(--s-4);
  }

  .thumb {
    width: 56px;
    height: 82px;
    border-radius: var(--r-md);
    overflow: hidden;
    box-shadow: var(--shadow-2), inset 0 0 0 var(--stroke-w) var(--glass-rim);
    flex: none;
  }

  .thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .thumb-fallback {
    width: 100%;
    height: 100%;
    background: var(--fill-2);
    display: grid;
    place-items: center;
    font-family: var(--font-display);
    font-size: 18px;
    font-weight: var(--display-weight);
    color: var(--text-1);
  }

  .head-meta {
    display: grid;
    gap: 4px;
    min-width: 0;
  }

  .head-meta h1 {
    font-size: var(--t-title-1);
    color: var(--text-1);
  }

  .head-specs {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
  }

  .head-specs .dot {
    color: var(--text-3);
  }

  .accent-txt {
    color: var(--accent-text);
  }

  .path-line {
    color: var(--text-3);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tab-panel {
    display: grid;
    gap: var(--s-4);
  }

  .ov-banner {
    align-items: center;
  }

  .ov-banner-text {
    flex: 1;
    min-width: 0;
  }

  .dl-panel {
    padding: var(--s-4);
    border-radius: var(--r-lg);
  }

  .dl-title {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    font-weight: 500;
  }

  .empty-panel {
    padding: var(--s-6);
    border-radius: var(--r-xl);
  }

  .libs-list {
    display: grid;
    gap: var(--s-3);
  }

  .lib-panel {
    padding: var(--s-4) var(--s-5);
    border-radius: var(--r-xl);
    display: grid;
    gap: var(--s-4);
    position: relative;
    z-index: 1;
  }

  .lib-panel:has(:global(.nv-select.is-open)),
  .lib-panel:focus-within {
    z-index: 20;
  }

  .lib-top {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--s-3);
  }

  .lib-title-row {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--s-2);
  }

  .lib-title-row h3 {
    font-family: var(--font-body);
    font-size: var(--t-headline);
    font-weight: 600;
    letter-spacing: 0;
  }

  .lib-path {
    margin-top: 4px;
    word-break: break-all;
  }

  .lib-actions {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--s-3);
    flex-wrap: wrap;
    padding-top: var(--s-3);
    border-top: var(--stroke-w) solid var(--hairline);
  }

  .picker-col {
    display: grid;
    gap: 6px;
  }

  .preset-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
    flex-wrap: wrap;
  }

  .configs-panel {
    border-radius: var(--r-lg);
    overflow: hidden;
  }

  .configs-panel .acc-head {
    gap: var(--s-2);
  }

  .acc-chev {
    margin-left: auto;
    display: inline-grid;
    place-items: center;
    color: var(--text-2);
    transition: transform var(--dur-2) var(--spring);
  }

  .configs-panel .acc-head[aria-expanded='true'] .acc-chev {
    transform: rotate(180deg);
  }

  .configs-body {
    border-top: var(--stroke-w) solid var(--hairline);
    padding: var(--s-3) var(--s-4) var(--s-4);
  }

  .file-entry + .file-entry {
    border-top: var(--stroke-w) solid var(--hairline);
  }

  .file-btn {
    min-height: 46px;
    padding: 0 var(--s-3);
  }

  .file-path {
    font-size: var(--t-caption);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .editor-panel {
    border-top: var(--stroke-w) solid var(--hairline);
    padding: var(--s-3);
    display: grid;
    gap: var(--s-3);
  }

  .editor-toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
    flex-wrap: wrap;
  }

  .editor-search {
    height: 34px;
    max-width: 280px;
    font-size: var(--t-caption);
  }

  .kv-tbl th {
    padding: 9px 12px;
  }

  .kv-tbl td {
    padding: 7px 12px;
    font-size: var(--t-caption);
  }

  .kv-tbl tr.is-dirty {
    background: var(--accent-soft);
  }

  .kv-input {
    height: 30px;
    padding: 0 10px;
    font-size: var(--t-caption);
  }

  .launch-panel {
    padding: var(--s-5);
    border-radius: var(--r-xl);
    display: grid;
    gap: var(--s-4);
  }

  .launch-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--s-4);
    flex-wrap: wrap;
  }

  .launch-head h3,
  .env-head h3 {
    font-family: var(--font-body);
    font-size: var(--t-headline);
    font-weight: 600;
    letter-spacing: 0;
  }

  .launch-desc {
    margin-top: 4px;
    max-width: 58ch;
  }

  .copy-box {
    display: grid;
    gap: 6px;
  }

  .copy-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
    padding: 6px 6px 6px 14px;
    border-radius: var(--r-md);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
  }

  .copy-row code {
    font-size: var(--t-caption);
    color: var(--text-1);
    overflow-x: auto;
  }

  .env-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
    flex-wrap: wrap;
  }

  .env-v {
    color: var(--accent-text);
    font-weight: 600;
  }
</style>
