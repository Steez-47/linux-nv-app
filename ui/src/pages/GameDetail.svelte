<script lang="ts">
  import {
    AlertTriangle,
    ArrowLeft,
    Check,
    ChevronDown,
    ChevronRight,
    Copy,
    Download,
    FileCode2,
    FolderOpen,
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
  import GlassSegmented from '../components/GlassSegmented.svelte'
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

  const TABS = [
    { value: 'overrides' as TabId, label: 'DLSS & Overrides' },
    { value: 'libraries' as TabId, label: 'DLSS Libraries' },
    { value: 'settings' as TabId, label: 'Game Settings' },
    { value: 'launch' as TabId, label: 'Launch' },
  ]

  let tab = $state<TabId>('overrides')
  let game = $state<Game | null>(null)
  let loading = $state(true)
  let heroFailed = $state(false)
  let coverFailed = $state(false)

  // Overrides tab
  let profileControls = $state<Control[]>([])

  // Libraries tab
  let dlssLibs = $state<DlssLibrary[]>([])
  let releasesByKind = $state<Record<DlssKind, DlssRelease[]>>({ sr: [], fg: [], rr: [] })
  let selectedVersion = $state<Record<DlssKind, string>>({ sr: '', fg: '', rr: '' })
  let downloadState = $state<DownloadProgress | null>(null)
  let busyLibKind = $state<DlssKind | null>(null)

  // Game settings tab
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

  // Launch tab
  let launchPreview = $state<LaunchPreview | null>(null)
  let launcherStatus = $state<LauncherStatus | null>(null)
  let copiedLaunch = $state(false)
  let busyLauncher = $state(false)

  let unlistenDlss: (() => void) | null = null

  const platform = $derived<'windows' | 'linux'>(game?.runtime.type === 'native' ? 'linux' : 'windows')
  const smoothMotionWarning = $derived(
    Boolean(profileControls.find((c) => c.id === 'nv.smoothMotion')?.value) &&
      Boolean(profileControls.find((c) => c.id === 'dlss.fg.override')?.value),
  )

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

      // Fetch available releases for each detected DLL kind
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
      if (updated) {
        curatedControls = curatedControls.map((c) => (c.id === control.id ? updated : c))
      }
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
    <button type="button" class="btn btn-ghost btn-sm" onclick={onback}>
      <ArrowLeft size={14} />
      <span>Back to Library</span>
    </button>
  </div>

  {#if loading || !game}
    <div class="glass-card" style="padding: 24px; display: flex; flex-direction: column; gap: 14px">
      <Skeleton width="260px" height="24px" />
      <Skeleton width="100%" height="90px" />
    </div>
  {:else}
    <!-- Game Banner -->
    <section class="banner glass-card-strong">
      {#if game.heroUrl && !heroFailed}
        <img
          class="banner-bg"
          src={imageSrc(game.heroUrl)}
          alt=""
          onerror={() => (heroFailed = true)}
        />
      {/if}
      <div class="banner-scrim"></div>

      <div class="banner-content">
        <div class="thumb">
          {#if game.coverUrl && !coverFailed}
            <img src={imageSrc(game.coverUrl)} alt={game.name} onerror={() => (coverFailed = true)} />
          {:else}
            <div class="thumb-fallback">{game.name.slice(0, 2).toUpperCase()}</div>
          {/if}
        </div>

        <div class="banner-meta">
          <div class="banner-badges">
            <span class="badge">
              {game.runtime.type === 'native' ? 'Native Linux' : game.runtime.type === 'proton' ? (game.runtime.version ?? 'Proton') : 'Wine'}
            </span>
            {#if game.appId}
              <span class="badge mono">AppID {game.appId}</span>
            {/if}
            {#if game.launchWrapperInstalled}
              <span class="badge badge-accent">
                <Terminal size={10} />
                <span>Wrapper Active</span>
              </span>
            {/if}
            {#if game.dlss.ngxUpdaterSrVersion}
              <span class="badge badge-info">NGX {game.dlss.ngxUpdaterSrVersion}</span>
            {/if}
          </div>

          <h1 class="game-heading">{game.name}</h1>

          <div class="path-line mono" title={game.installDir}>
            <FolderOpen size={12} />
            <span>{game.installDir}</span>
          </div>
        </div>
      </div>
    </section>

    <!-- Tab Strip -->
    <div class="tab-bar">
      <GlassSegmented options={TABS} value={tab} onchange={(v) => (tab = v)} ariaLabel="Game detail sections" />
    </div>

    <!-- TAB 1: DLSS & Overrides -->
    {#if tab === 'overrides'}
      <div class="tab-panel page-enter">
        <div class="info-banner glass-card">
          <div class="info-banner-text">
            <Sparkles size={15} />
            <span>
              {#if overrideCount > 0}
                <strong>{overrideCount} per-game override{overrideCount > 1 ? 's' : ''}</strong> active. Unmodified controls inherit from your Global DLSS Profile.
              {:else}
                All controls are currently <strong>inherited from Global</strong>. Edit any setting below to override it for this game.
              {/if}
            </span>
          </div>
          {#if overrideCount > 0}
            <button type="button" class="btn btn-sm" onclick={handleResetProfile}>
              <RotateCcw size={12} />
              <span>Reset all to Global</span>
            </button>
          {/if}
        </div>

        {#if smoothMotionWarning}
          <div class="alert-banner warning">
            <AlertTriangle size={15} />
            <span>Smooth Motion and DLSS Frame Generation are both enabled — NVIDIA recommends disabling one to avoid frame-pacing conflicts.</span>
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
          <div class="info-banner glass-card">
            <div class="info-banner-text">
              <Sparkles size={15} />
              <span>
                NGX Auto-Updater active in Proton prefix — driver-managed DLSS SR version <strong class="mono">{game.dlss.ngxUpdaterSrVersion}</strong>.
              </span>
            </div>
            <span class="badge badge-accent">PROTON_ENABLE_NGX_UPDATER</span>
          </div>
        {/if}

        {#if downloadState}
          {@const pct = downloadState.total ? Math.round((downloadState.downloaded / downloadState.total) * 100) : 0}
          <div class="download-card glass-card">
            <div class="dl-head">
              <span class="dl-title">
                <Download size={14} />
                <span>Downloading DLSS {downloadState.kind.toUpperCase()} v{downloadState.version}…</span>
              </span>
              <span class="mono">{pct}%</span>
            </div>
            <div class="progress-track">
              <div class="progress-fill" style="width: {pct}%"></div>
            </div>
          </div>
        {/if}

        {#if dlssLibs.length === 0}
          <div class="empty-tab glass-card">
            <Package size={26} />
            <h3>No DLSS libraries detected</h3>
            <p>No <code>nvngx_dlss*.dll</code> or <code>libnvidia-ngx-dlss.so</code> files were found inside this game's installation folder.</p>
          </div>
        {:else}
          <div class="libs-list">
            {#each dlssLibs as lib (lib.kind + lib.path)}
              {@const rels = releasesByKind[lib.kind] ?? []}
              {@const picked = selectedVersion[lib.kind] ?? ''}
              {@const pickedRel = rels.find((r) => r.version === picked)}
              {@const isBusy = busyLibKind === lib.kind}
              <div class="lib-card glass-card">
                <div class="lib-top">
                  <div>
                    <div class="lib-title-row">
                      <h3>{dlssKindTitle(lib.kind)}</h3>
                      <span class="badge badge-accent mono">{lib.version ?? 'Unknown'}</span>
                      {#if lib.hasBackup}
                        <span class="badge badge-info mono">Backup {lib.backupVersion ?? 'saved'}</span>
                      {/if}
                    </div>
                    <p class="lib-path mono">{lib.fileName} · {lib.path}</p>
                  </div>

                  <button
                    type="button"
                    class="btn btn-ghost btn-sm"
                    title="Refresh available DLSS releases"
                    onclick={() => handleRefreshReleases(lib.kind)}
                  >
                    <RefreshCw size={13} />
                    <span>Refresh</span>
                  </button>
                </div>

                <div class="lib-actions">
                  <div class="picker-col">
                    <span class="picker-label">Target release ({platform})</span>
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

                  <div class="lib-btns">
                    <button
                      type="button"
                      class="btn btn-primary"
                      disabled={isBusy || !picked || picked === lib.version}
                      onclick={() => handleSwapDll(lib)}
                    >
                      <Download size={14} />
                      <span>{pickedRel?.cached ? 'Swap DLL' : 'Download & Swap'}</span>
                    </button>

                    {#if lib.hasBackup}
                      <button
                        type="button"
                        class="btn"
                        disabled={isBusy}
                        onclick={() => handleRestoreDll(lib)}
                      >
                        <RotateCcw size={14} />
                        <span>Restore backup</span>
                      </button>
                    {/if}
                  </div>
                </div>
              </div>
            {/each}
          </div>
        {/if}
      </div>

    <!-- TAB 3: Game Settings -->
    {:else if tab === 'settings'}
      <div class="tab-panel page-enter">
        {#if presets.length > 0}
          <div class="preset-bar glass-card">
            <span class="preset-label">Quality Presets</span>
            <div class="preset-btns">
              {#each presets as p}
                <button type="button" class="btn btn-sm" onclick={() => handleApplyPreset(p)}>
                  {p.charAt(0).toUpperCase() + p.slice(1)}
                </button>
              {/each}
            </div>
          </div>
        {/if}

        {#if curatedControls.length > 0}
          <ControlRenderer controls={curatedControls} onchange={handleCuratedChange} />
        {:else}
          <div class="info-banner glass-card">
            <div class="info-banner-text">
              <FileCode2 size={15} />
              <span>No curated settings profile for this title yet. You can inspect and edit raw config files below.</span>
            </div>
          </div>
        {/if}

        <!-- Advanced: All Config Files -->
        <section class="configs-section glass-card">
          <button
            type="button"
            class="configs-toggle"
            onclick={() => (showAllConfigs = !showAllConfigs)}
          >
            <div class="configs-toggle-left">
              {#if showAllConfigs}
                <ChevronDown size={15} />
              {:else}
                <ChevronRight size={15} />
              {/if}
              <FileCode2 size={15} />
              <span>All config files</span>
              <span class="badge mono">{configFiles.length}</span>
            </div>
            <span class="badge">Advanced</span>
          </button>

          {#if showAllConfigs}
            <div class="configs-body">
              {#if configFiles.length === 0}
                <p class="muted-note">No config files discovered for this game.</p>
              {:else}
                {#each configFiles as file (file.id)}
                  {@const isOpen = activeFileId === file.id}
                  <div class="file-item" class:open={isOpen}>
                    <button
                      type="button"
                      class="file-row"
                      onclick={() => openConfigFile(file.id)}
                    >
                      <div class="file-meta">
                        <span class="badge mono">{file.format.toUpperCase()}</span>
                        <span class="file-path mono">{file.displayPath}</span>
                        {#if file.hasBackup}
                          <span class="badge badge-info">Backup</span>
                        {/if}
                      </div>
                      <span class="file-size mono">{(file.sizeBytes / 1024).toFixed(1)} KB</span>
                    </button>

                    {#if isOpen}
                      <div class="editor-panel">
                        <div class="editor-toolbar">
                          <input
                            type="search"
                            class="glass-input editor-search"
                            placeholder="Filter keys or sections…"
                            bind:value={configFilter}
                          />
                          <div class="editor-actions">
                            {#if file.hasBackup}
                              <button
                                type="button"
                                class="btn btn-sm"
                                onclick={() => handleRestoreConfig(file.id)}
                              >
                                <RotateCcw size={12} />
                                <span>Restore backup</span>
                              </button>
                            {/if}
                            <button
                              type="button"
                              class="btn btn-primary btn-sm"
                              disabled={dirtyEdits.length === 0 || savingConfig}
                              onclick={handleSaveConfig}
                            >
                              <Save size={12} />
                              <span>Save{dirtyEdits.length > 0 ? ` (${dirtyEdits.length})` : ''}</span>
                            </button>
                          </div>
                        </div>

                        {#if loadingEntries}
                          <div style="padding: 12px"><Skeleton height="80px" /></div>
                        {:else}
                          <div class="kv-table">
                            <div class="kv-head">
                              <span>Section</span>
                              <span>Key</span>
                              <span>Value</span>
                            </div>
                            {#each filteredConfigEntries as entry (entryKey(entry))}
                              {@const k = entryKey(entry)}
                              {@const val = k in configDrafts ? configDrafts[k] : entry.value}
                              {@const isDirty = k in configDrafts && configDrafts[k] !== entry.value}
                              <div class="kv-row" class:dirty={isDirty}>
                                <span class="kv-section mono">[{entry.section}]</span>
                                <span class="kv-key mono">{entry.key}</span>
                                <input
                                  type="text"
                                  class="glass-input kv-input mono"
                                  value={val}
                                  oninput={(e) => {
                                    configDrafts = { ...configDrafts, [k]: (e.currentTarget as HTMLInputElement).value }
                                  }}
                                />
                              </div>
                            {/each}
                          </div>
                        {/if}
                      </div>
                    {/if}
                  </div>
                {/each}
              {/if}
            </div>
          {/if}
        </section>
      </div>

    <!-- TAB 4: Launch -->
    {:else if tab === 'launch'}
      <div class="tab-panel page-enter">
        <!-- Launcher Status -->
        <section class="glass-card launch-card">
          <div class="launch-head">
            <div>
              <h3>Steam Launch Wrapper</h3>
              <p class="launch-desc">
                Wraps the game launch with <code class="mono">{launcherStatus?.wrapperPath ?? 'nv-control-run'}</code> to inject your merged global + per-game DLSS environment variables and wrappers.
              </p>
            </div>
            <div class="launch-btns">
              {#if game.launchWrapperInstalled}
                <button
                  type="button"
                  class="btn btn-danger"
                  disabled={busyLauncher}
                  onclick={() => handleLauncherToggle(false)}
                >
                  <Trash2 size={14} />
                  <span>Uninstall wrapper</span>
                </button>
              {:else}
                <button
                  type="button"
                  class="btn btn-primary"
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
            <div class="alert-banner warning">
              <AlertTriangle size={15} />
              <span>
                <strong>Steam is currently running.</strong> Close Steam before installing or uninstalling the launch wrapper automatically, or paste the launch options string manually below.
              </span>
            </div>
          {/if}

          {#if launchPreview}
            <div class="copy-box">
              <div class="copy-label">Manual Steam Launch Options</div>
              <div class="copy-row">
                <code class="mono selectable">{launchPreview.steamLaunchOptions}</code>
                <button type="button" class="btn btn-sm" onclick={copySteamLaunchOptions}>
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

        <!-- Effective Environment Preview -->
        {#if launchPreview}
          <section class="glass-card env-card">
            <div class="env-head">
              <h3>Effective Launch Environment</h3>
              <div class="wrappers-row">
                {#each launchPreview.wrappers as w}
                  <span class="badge badge-accent mono">{w}</span>
                {/each}
                <span class="badge mono">{launchPreview.env.length} vars</span>
              </div>
            </div>

            {#if launchPreview.env.length === 0}
              <p class="muted-note">No environment overrides will be exported for this game.</p>
            {:else}
              <div class="env-table">
                {#each launchPreview.env as item (item.key)}
                  <div class="env-row">
                    <span class="env-key mono selectable">{item.key}</span>
                    <span class="env-val mono selectable">{item.value}</span>
                    <span class="env-src mono">{item.sourceControl ?? 'custom'}</span>
                  </div>
                {/each}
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
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .top-nav {
    display: flex;
    align-items: center;
  }

  .banner {
    position: relative;
    overflow: hidden;
    padding: 20px 22px;
  }

  .banner-bg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    opacity: 0.28;
    filter: blur(10px) saturate(1.25);
    transform: scale(1.06);
    pointer-events: none;
  }

  .banner-scrim {
    position: absolute;
    inset: 0;
    background: linear-gradient(90deg, rgb(8 11 16 / 0.78) 0%, rgb(8 11 16 / 0.42) 100%);
    pointer-events: none;
  }

  :root[data-theme="light"] .banner-scrim {
    background: linear-gradient(90deg, rgb(255 255 255 / 0.84) 0%, rgb(255 255 255 / 0.56) 100%);
  }

  .banner-content {
    position: relative;
    display: flex;
    align-items: center;
    gap: 18px;
  }

  .thumb {
    width: 64px;
    height: 94px;
    border-radius: var(--radius-sm);
    overflow: hidden;
    border: 1px solid var(--glass-highlight);
    box-shadow: 0 10px 26px -8px rgb(0 0 0 / 0.55);
    flex-shrink: 0;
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
    background: linear-gradient(145deg, rgb(var(--accent-rgb) / 0.5), rgb(40 60 110 / 0.7));
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 20px;
    font-weight: 700;
    color: #fff;
  }

  .banner-meta {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }

  .banner-badges {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .game-heading {
    font-size: 23px;
    font-weight: 700;
    letter-spacing: -0.025em;
    color: var(--text);
    line-height: 1.15;
  }

  .path-line {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 11.5px;
    color: var(--text-2);
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tab-bar {
    display: flex;
    align-items: center;
  }

  .tab-panel {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .info-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    flex-wrap: wrap;
    padding: 13px 16px;
  }

  .info-banner-text {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    font-size: 12.5px;
    color: var(--text-2);
  }

  .info-banner-text strong {
    color: var(--text);
    font-weight: 620;
  }

  .alert-banner {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 12px 15px;
    border-radius: var(--radius-md);
    font-size: 12.5px;
    line-height: 1.45;
  }

  .alert-banner.warning {
    background: rgb(255 184 77 / 0.13);
    border: 1px solid rgb(255 184 77 / 0.34);
    color: var(--text);
  }

  .download-card {
    padding: 14px 18px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .dl-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 12.5px;
  }

  .dl-title {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    font-weight: 580;
  }

  .progress-track {
    height: 7px;
    border-radius: 999px;
    background: var(--surface-input);
    overflow: hidden;
  }

  .progress-fill {
    height: 100%;
    border-radius: 999px;
    background: linear-gradient(90deg, rgb(var(--accent-rgb) / 0.75), var(--accent));
    transition: width 120ms linear;
  }

  .libs-list {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .lib-card {
    padding: 16px 18px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .lib-top {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
  }

  .lib-title-row {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
  }

  .lib-title-row h3 {
    font-size: 14.5px;
    font-weight: 630;
  }

  .lib-path {
    margin-top: 4px;
    font-size: 11.5px;
    color: var(--text-3);
    word-break: break-all;
  }

  .lib-actions {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 14px;
    flex-wrap: wrap;
    padding-top: 12px;
    border-top: 1px solid var(--divider);
  }

  .picker-col {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .picker-label {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-3);
  }

  .lib-btns {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .empty-tab {
    padding: 40px 20px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    text-align: center;
    color: var(--text-2);
  }

  .empty-tab h3 {
    color: var(--text);
    font-size: 15px;
  }

  .preset-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
    padding: 12px 18px;
  }

  .preset-label {
    font-size: 12.5px;
    font-weight: 600;
    color: var(--text-2);
  }

  .preset-btns {
    display: flex;
    align-items: center;
    gap: 7px;
    flex-wrap: wrap;
  }

  .configs-section {
    overflow: hidden;
  }

  .configs-toggle {
    width: 100%;
    padding: 14px 18px;
    border: none;
    background: transparent;
    color: var(--text);
    font-family: inherit;
    font-size: 13.5px;
    font-weight: 600;
    display: flex;
    align-items: center;
    justify-content: space-between;
    cursor: pointer;
    transition: background var(--dur-fast);
  }

  .configs-toggle:hover {
    background: var(--surface-subtle);
  }

  .configs-toggle-left {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }

  .configs-body {
    border-top: 1px solid var(--divider);
    padding: 10px 14px 14px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .file-item {
    border-radius: var(--radius-sm);
    border: 1px solid var(--divider);
    background: var(--surface-subtle);
    overflow: hidden;
  }

  .file-row {
    width: 100%;
    padding: 10px 12px;
    border: none;
    background: transparent;
    color: var(--text);
    font-family: inherit;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    cursor: pointer;
    text-align: left;
  }

  .file-row:hover {
    background: var(--surface-pill);
  }

  .file-meta {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .file-path {
    font-size: 12px;
    color: var(--text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .file-size {
    font-size: 11.5px;
    color: var(--text-3);
    flex-shrink: 0;
  }

  .editor-panel {
    border-top: 1px solid var(--divider);
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .editor-toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .editor-search {
    height: 30px;
    font-size: 12px;
    min-width: 180px;
    flex: 1;
    max-width: 280px;
  }

  .editor-actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .kv-table {
    display: flex;
    flex-direction: column;
    border-radius: var(--radius-xs);
    border: 1px solid var(--divider);
    overflow: hidden;
  }

  .kv-head,
  .kv-row {
    display: grid;
    grid-template-columns: 120px minmax(140px, 1fr) minmax(150px, 1.2fr);
    align-items: center;
    gap: 10px;
    padding: 7px 10px;
  }

  .kv-head {
    background: var(--surface-pill);
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-3);
  }

  .kv-row {
    border-top: 1px solid var(--divider);
    font-size: 12px;
  }

  .kv-row.dirty {
    background: rgb(var(--accent-rgb) / 0.08);
  }

  .kv-section {
    color: var(--text-3);
    font-size: 11.5px;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .kv-key {
    color: var(--text);
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .kv-input {
    height: 28px;
    font-size: 12px;
    width: 100%;
  }

  .launch-card,
  .env-card {
    padding: 18px 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .launch-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
    flex-wrap: wrap;
  }

  .launch-head h3,
  .env-head h3 {
    font-size: 15px;
    font-weight: 630;
  }

  .launch-desc {
    margin-top: 4px;
    font-size: 12.5px;
    color: var(--text-2);
    max-width: 560px;
  }

  .copy-box {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .copy-label {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-3);
  }

  .copy-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 8px 10px 8px 14px;
    border-radius: var(--radius-sm);
    background: var(--surface-input);
    border: 1px solid var(--glass-border);
  }

  .copy-row code {
    font-size: 12.5px;
    color: var(--text);
  }

  .env-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .wrappers-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .env-table {
    display: flex;
    flex-direction: column;
    border-radius: var(--radius-sm);
    border: 1px solid var(--divider);
    overflow: hidden;
  }

  .env-row {
    display: grid;
    grid-template-columns: minmax(220px, 1.8fr) minmax(110px, 0.8fr) 130px;
    gap: 10px;
    padding: 9px 12px;
    font-size: 12px;
    border-top: 1px solid var(--divider);
  }

  .env-row:first-child {
    border-top: none;
  }

  .env-key {
    color: var(--text);
    word-break: break-all;
  }

  .env-val {
    color: var(--accent);
    font-weight: 560;
    word-break: break-all;
  }

  .env-src {
    color: var(--text-3);
    text-align: right;
    font-size: 11px;
  }

  .muted-note {
    font-size: 12.5px;
    color: var(--text-3);
  }
</style>
