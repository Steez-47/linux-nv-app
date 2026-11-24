<script lang="ts">
  import {
    AlertTriangle,
    ArrowLeft,
    ArrowRight,
    Check,
    CheckCircle2,
    Copy,
    Download,
    FileCode2,
    Info,
    Package,
    RefreshCw,
    RotateCcw,
    Save,
    Sparkles,
    Terminal,
    Trash2,
  } from '@lucide/svelte'
  import { onDestroy, onMount } from 'svelte'
  import ControlWorkspace from '../components/ControlWorkspace.svelte'
  import GlassSelect from '../components/GlassSelect.svelte'
  import Skeleton from '../components/Skeleton.svelte'
  import { api, errorMessage, events, imageSrc } from '../lib/api'
  import { toasts } from '../lib/stores/toasts.svelte'
  import {
    GLOBAL_PROFILE_ID,
    type ConfigEdit,
    type ConfigEntry,
    type ConfigFile,
    type Control,
    type DlssKind,
    type DlssLibrary,
    type DlssRelease,
    type DownloadProgress,
    type Game,
    type Json,
    type LaunchPreview,
    type LauncherStatus,
  } from '../lib/types'

  type TabId = 'overrides' | 'libraries' | 'settings' | 'launch'

  interface Props {
    gameId: string
    onback: () => void
    onupdated?: (game: Game) => void
  }

  let { gameId, onback, onupdated }: Props = $props()

  const TABS: { value: TabId; label: string }[] = [
    { value: 'overrides', label: 'Profile & DLSS' },
    { value: 'libraries', label: 'DLSS Files (DLLs)' },
    { value: 'settings', label: 'In-Game Config' },
    { value: 'launch', label: 'Launch & Env' },
  ]

  let tab = $state<TabId>('overrides')
  let tabEls = $state<(HTMLButtonElement | null)[]>([])
  let inkLeft = $state(0)
  let inkWidth = $state(0)

  let game = $state<Game | null>(null)
  let loading = $state(true)
  let coverFailed = $state(false)

  let profileControls = $state<Control[]>([])
  let globalControls = $state<Control[]>([])
  let dlssLibs = $state<DlssLibrary[]>([])
  let releasesByKind = $state<Record<DlssKind, DlssRelease[]>>({ sr: [], fg: [], rr: [] })
  let selectedVersion = $state<Record<DlssKind, string>>({ sr: '', fg: '', rr: '' })
  let downloadState = $state<DownloadProgress | null>(null)
  let busyLibKind = $state<DlssKind | null>(null)

  let curatedControls = $state<Control[]>([])
  let presets = $state<string[]>([])
  let configFiles = $state<ConfigFile[]>([])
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

  // Build map of Global values so inherited per-game controls show their TRUE effective Global value!
  const inheritedValues = $derived.by<Record<string, Json>>(() => {
    const out: Record<string, Json> = {}
    for (const c of globalControls) {
      out[c.id] = c.value
    }
    return out
  })

  function effectiveVal(id: string): Json {
    const c = profileControls.find((x) => x.id === id)
    if (!c) return null
    if (c.value !== null && c.value !== undefined) return c.value
    return inheritedValues[id] ?? c.default
  }

  const smoothMotionWarning = $derived(
    Boolean(effectiveVal('nv.smoothMotion')) && Boolean(effectiveVal('dlss.fg.override')),
  )

  const overrideCount = $derived(profileControls.filter((c) => c.available && !c.inherited).length)
  const overrideIdSet = $derived(new Set(profileControls.filter((c) => !c.inherited).map((c) => c.id)))
  const activeConfigFile = $derived(configFiles.find((f) => f.id === activeFileId) ?? null)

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
      const [g, prof, glob, libs, curated, gamePresets, files, preview, lStatus] = await Promise.all([
        api.gameGet(gameId),
        api.profileControls(gameId),
        api.profileControls(GLOBAL_PROFILE_ID).catch(() => [] as Control[]),
        api.dlssScan(gameId).catch(() => []),
        api.gameSettings(gameId).catch(() => []),
        api.gamePresets(gameId).catch(() => []),
        api.gameConfigFiles(gameId).catch(() => []),
        api.launchPreview(gameId).catch(() => null),
        api.launcherStatus().catch(() => null),
      ])
      game = g
      profileControls = prof
      globalControls = glob
      dlssLibs = libs
      curatedControls = curated
      presets = gamePresets
      configFiles = files
      launchPreview = preview
      launcherStatus = lStatus

      // Auto-select the highest-relevance config file in the 2-pane explorer
      if (files.length > 0 && !activeFileId) {
        void selectConfigFile(files[0].id)
      }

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
      toasts.success(`Applied “${preset}” preset`)
    } catch (e) {
      toasts.error(errorMessage(e))
    }
  }

  async function selectConfigFile(fileId: string) {
    activeFileId = fileId
    loadingEntries = true
    configDrafts = {}
    configFilter = ''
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
</script>

<div class="detail-page page-enter">
  <div class="top-nav">
    <button type="button" class="btn btn--plain btn--sm pressable" onclick={onback}>
      <ArrowLeft size={15} />
      <span>All Games</span>
    </button>
  </div>

  {#if loading || !game}
    <div class="glass skel-panel">
      <Skeleton width="260px" height="24px" />
      <Skeleton width="100%" height="90px" />
    </div>
  {:else}
    <!-- Game Identity & Wrapper Status Header -->
    <header class="glass game-head">
      <div class="gh-left">
        <div class="thumb">
          {#if game.coverUrl && !coverFailed}
            <img src={imageSrc(game.coverUrl)} alt={game.name} onerror={() => (coverFailed = true)} />
          {:else}
            <div class="thumb-fallback">{game.name.slice(0, 2).toUpperCase()}</div>
          {/if}
        </div>

        <div class="head-meta">
          <h1>{game.name}</h1>
          <div class="head-badges">
            <span class="badge mono">
              {game.runtime.type === 'native'
                ? 'Native Linux'
                : game.runtime.type === 'proton'
                  ? (game.runtime.version ?? 'Proton')
                  : 'Wine'}
            </span>
            {#if game.appId}
              <span class="badge mono">AppID {game.appId}</span>
            {/if}
            {#if game.dlss.ngxUpdaterSrVersion}
              <span class="badge tone-info mono">NGX {game.dlss.ngxUpdaterSrVersion}</span>
            {:else if game.dlss.srVersion}
              <span class="badge mono">DLSS {game.dlss.srVersion}</span>
            {/if}
            {#if overrideCount > 0}
              <span class="badge tone-info">{overrideCount} custom override{overrideCount === 1 ? '' : 's'}</span>
            {/if}
          </div>
          <p class="caption mono path-line" title={game.installDir}>{game.installDir}</p>
        </div>
      </div>

      <div class="gh-right">
        {#if game.launchWrapperInstalled}
          <span class="badge tone-ok">
            <CheckCircle2 size={12} />
            <span>Launch wrapper active</span>
          </span>
        {:else}
          <button
            type="button"
            class="btn btn--filled btn--sm pressable"
            onclick={() => (tab = 'launch')}
          >
            <Terminal size={13} />
            <span>Set up launch wrapper</span>
          </button>
        {/if}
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
            <span>{t.label}</span>
            {#if t.value === 'overrides' && overrideCount > 0}
              <span class="tab-pill mono">{overrideCount}</span>
            {:else if t.value === 'libraries' && dlssLibs.length > 0}
              <span class="tab-pill mono">{dlssLibs.length}</span>
            {:else if t.value === 'settings' && configFiles.length > 0}
              <span class="tab-pill mono">{configFiles.length}</span>
            {/if}
          </button>
        {/each}
        <span
          class="tab-ink"
          style="width: {inkWidth}px; transform: translateX({inkLeft}px)"
          aria-hidden="true"
        ></span>
      </div>
    </div>

    <!-- TAB 1: Profile & DLSS -->
    {#if tab === 'overrides'}
      <div class="tab-panel page-enter">
        {#if !game.launchWrapperInstalled}
          <div class="banner tone-warn ov-banner">
            <AlertTriangle size={16} />
            <div class="ov-banner-text">
              <strong>Steam launch wrapper is not installed for this game yet</strong>
              <p>
                Your profile settings are saved, but Steam won’t inject them until you route this title through <code class="mono">nv-control-run %command%</code>.
              </p>
            </div>
            <button type="button" class="btn btn--glass btn--sm pressable" onclick={() => (tab = 'launch')}>
              <span>Open Launch setup</span>
              <ArrowRight size={13} />
            </button>
          </div>
        {/if}

        <div class="banner tone-info ov-banner">
          <Sparkles size={16} />
          <div class="ov-banner-text">
            <strong>
              {overrideCount > 0
                ? `${overrideCount} per-game override${overrideCount > 1 ? 's' : ''} active`
                : 'Inheriting all settings from Global Profile'}
            </strong>
            <p>
              {overrideCount > 0
                ? 'Everything else automatically inherits from your Global Profile (shown next to each control).'
                : 'Every setting below shows its current Global value. Change any control to customize it only for this game.'}
            </p>
          </div>
          {#if overrideCount > 0}
            <button type="button" class="btn btn--glass btn--sm pressable" onclick={handleResetProfile}>
              <RotateCcw size={13} />
              <span>Reset all to Global</span>
            </button>
          {/if}
        </div>

        {#if smoothMotionWarning}
          <div class="banner tone-warn">
            <AlertTriangle size={16} />
            <div>
              <strong>Frame-generation conflict</strong>
              <p>Smooth Motion and DLSS Frame Generation are both active — disable one to prevent frame-pacing issues.</p>
            </div>
          </div>
        {/if}

        <ControlWorkspace
          controls={profileControls}
          domain="profile"
          inheritable={true}
          {inheritedValues}
          timingHint="Applied on next launch"
          onchange={handleProfileChange}
          onresetInherit={(c) => handleProfileChange(c, null)}
        />
      </div>

    <!-- TAB 2: DLSS Libraries -->
    {:else if tab === 'libraries'}
      <div class="tab-panel page-enter">
        <!-- Clear Explainer: NGX Updater vs Manual DLL Swap -->
        <div class="dlss-compare">
          <div class="glass compare-card">
            <div class="cc-head">
              <span class="badge tone-info">Automatic (Recommended)</span>
              {#if game.dlss.ngxUpdaterSrVersion}
                <span class="badge tone-ok mono">Active · v{game.dlss.ngxUpdaterSrVersion}</span>
              {/if}
            </div>
            <h3>Proton NGX Auto-Updater</h3>
            <p class="caption">
              When enabled in your Profile (Proton & Libraries), NVIDIA automatically downloads the newest signed DLSS binaries into this game’s Proton prefix — no manual file replacement needed.
            </p>
          </div>

          <div class="glass compare-card">
            <div class="cc-head">
              <span class="badge">Manual control</span>
            </div>
            <h3>Direct DLL File Swap</h3>
            <p class="caption">
              Replaces the game’s shipped <code class="mono">nvngx_dlss*.dll</code> on disk with a specific release from NVIDIA’s repository. NV Control always keeps a one-click backup of the original file.
            </p>
          </div>
        </div>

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
              {@const isBusy = busyLibKind === lib.kind}
              <section class="glass lib-panel">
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
                    class="btn btn--plain btn--sm pressable"
                    onclick={() => handleRefreshReleases(lib.kind)}
                  >
                    <RefreshCw size={14} />
                    <span>Refresh versions</span>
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
                        <span>Restore original</span>
                      </button>
                    {/if}
                  </div>
                </div>
              </section>
            {/each}
          </div>
        {/if}
      </div>

    <!-- TAB 3: In-Game Config -->
    {:else if tab === 'settings'}
      <div class="tab-panel page-enter">
        {#if presets.length > 0}
          <div class="glass preset-bar">
            <div>
              <strong>Quick quality presets</strong>
              <p class="caption">Applies curated graphics values directly to this game’s config file (automatic backup created).</p>
            </div>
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
          <ControlWorkspace
            controls={curatedControls}
            domain="game-settings"
            timingHint="Written to game config (restart game to apply)"
            onchange={handleCuratedChange}
          />
        {:else}
          <div class="banner tone-info">
            <Info size={16} />
            <div>
              <strong>No curated settings descriptor for this title yet</strong>
              <p>You can still browse and safely edit any discovered INI / XML / JSON / CFG config files below.</p>
            </div>
          </div>
        {/if}

        <!-- 2-Pane Raw Config File Explorer -->
        <section class="glass config-explorer">
          <div class="ce-head">
            <div>
              <h3>Discovered Config Files</h3>
              <p class="caption">NV Control backs up each file (<code class="mono">.nvctl-bak</code>) before saving edits.</p>
            </div>
            <span class="badge mono">{configFiles.length} found</span>
          </div>

          {#if configFiles.length === 0}
            <p class="caption ce-empty">No configuration files were discovered for this game yet (launch the game once so it generates its settings).</p>
          {:else}
            <div class="ce-grid">
              <div class="ce-files">
                {#each configFiles as file (file.id)}
                  {@const active = activeFileId === file.id}
                  <button
                    type="button"
                    class="ce-file-btn pressable"
                    class:is-active={active}
                    onclick={() => selectConfigFile(file.id)}
                  >
                    <div class="ce-file-top">
                      <span class="badge mono ce-fmt">{file.format.toUpperCase()}</span>
                      {#if file.hasBackup}
                        <span class="badge tone-info ce-fmt">Backup</span>
                      {/if}
                      <span class="ce-size mono">{(file.sizeBytes / 1024).toFixed(1)} KB</span>
                    </div>
                    <span class="ce-file-path mono" title={file.displayPath}>{file.displayPath}</span>
                  </button>
                {/each}
              </div>

              <div class="ce-editor">
                {#if activeConfigFile}
                  <div class="editor-toolbar">
                    <input
                      type="search"
                      class="input input--plain editor-search"
                      placeholder="Filter keys or sections…"
                      bind:value={configFilter}
                    />
                    <div class="row">
                      {#if activeConfigFile.hasBackup}
                        <button
                          type="button"
                          class="btn btn--glass btn--sm pressable"
                          onclick={() => handleRestoreConfig(activeConfigFile.id)}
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
                    <div style="padding: 12px"><Skeleton height="120px" /></div>
                  {:else}
                    <div class="table-wrap ce-tbl-wrap">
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
                {:else}
                  <div class="ce-pick-note caption">
                    <FileCode2 size={18} />
                    <span>Select a file on the left to inspect or edit its entries.</span>
                  </div>
                {/if}
              </div>
            </div>
          {/if}
        </section>
      </div>

    <!-- TAB 4: Launch & Env -->
    {:else if tab === 'launch'}
      <div class="tab-panel page-enter">
        <!-- Visual 4-Step Launch Pipeline -->
        <section class="glass pipeline-card">
          <h3>How launch overrides reach {game.name}</h3>
          <div class="pipeline">
            <div class="pipe-step">
              <span class="pipe-num mono">1</span>
              <strong>Global Profile</strong>
              <span class="caption">Base defaults</span>
            </div>
            <span class="pipe-arrow" aria-hidden="true"><ArrowRight size={14} /></span>
            <div class="pipe-step" class:is-lit={overrideCount > 0}>
              <span class="pipe-num mono">2</span>
              <strong>Game Overrides</strong>
              <span class="caption">{overrideCount > 0 ? `${overrideCount} custom` : 'None (using Global)'}</span>
            </div>
            <span class="pipe-arrow" aria-hidden="true"><ArrowRight size={14} /></span>
            <div class="pipe-step" class:is-ok={game.launchWrapperInstalled} class:is-warn={!game.launchWrapperInstalled}>
              <span class="pipe-num mono">3</span>
              <strong>nv-control-run</strong>
              <span class="caption">{game.launchWrapperInstalled ? 'Installed in Steam' : 'Needs install'}</span>
            </div>
            <span class="pipe-arrow" aria-hidden="true"><ArrowRight size={14} /></span>
            <div class="pipe-step">
              <span class="pipe-num mono">4</span>
              <strong>Game Launch</strong>
              <span class="caption">{launchPreview?.env.length ?? 0} vars exported</span>
            </div>
          </div>
        </section>

        <section class="glass launch-panel">
          <div class="launch-head">
            <div>
              <h3>Steam launch wrapper</h3>
              <p class="caption launch-desc">
                Sets this game’s Steam Launch Options to <code class="mono">{launchPreview?.steamLaunchOptions ?? 'nv-control-run %command%'}</code> so every change you make in NV Control takes effect automatically.
              </p>
            </div>

            <div>
              {#if game.launchWrapperInstalled}
                <button
                  type="button"
                  class="btn btn--danger btn--sm pressable"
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
                <p>Steam overwrites <code>localconfig.vdf</code> on exit. Close Steam before clicking Install/Uninstall, or paste the command below directly into Steam → Properties → Launch Options.</p>
              </div>
            </div>
          {/if}

          {#if launchPreview}
            <div class="copy-box">
              <span class="label">Manual Steam Launch Options</span>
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
          <section class="glass env-panel">
            <div class="env-head">
              <div>
                <h3>Effective launch environment</h3>
                <p class="caption">Exact environment variables and command wrappers that will be injected on next launch.</p>
              </div>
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
                <table class="tbl env-tbl">
                  <thead>
                    <tr>
                      <th>Variable</th>
                      <th>Value</th>
                      <th>Source</th>
                      <th>Origin</th>
                    </tr>
                  </thead>
                  <tbody>
                    {#each launchPreview.env as item (item.key)}
                      {@const fromGame = Boolean(item.sourceControl && overrideIdSet.has(item.sourceControl))}
                      <tr>
                        <td class="mono selectable">{item.key}</td>
                        <td class="mono env-val selectable">{item.value}</td>
                        <td class="mono faint">{item.sourceControl ?? 'custom'}</td>
                        <td>
                          {#if fromGame}
                            <span class="badge tone-info env-orig">Game override</span>
                          {:else}
                            <span class="badge env-orig">Global</span>
                          {/if}
                        </td>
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

  /* Game Header */
  .game-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-4);
    flex-wrap: wrap;
    padding: var(--s-4) var(--s-5);
    border-radius: var(--r-xl);
  }

  .gh-left {
    display: flex;
    align-items: center;
    gap: var(--s-4);
    min-width: 0;
    flex: 1 1 320px;
  }

  .thumb {
    width: 60px;
    height: 86px;
    border-radius: var(--r-md);
    overflow: hidden;
    flex: none;
    background: var(--fill);
    box-shadow: var(--shadow-2), inset 0 0 0 var(--stroke-w) var(--glass-rim);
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
    display: grid;
    place-items: center;
    font-family: var(--font-display);
    font-size: 20px;
    font-weight: var(--display-weight);
    color: var(--text-1);
    background: var(--glass);
  }

  .head-meta {
    display: grid;
    gap: 6px;
    min-width: 0;
  }

  .head-meta h1 {
    font-size: var(--t-title-1);
    color: var(--text-1);
  }

  .head-badges {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .head-badges .badge {
    height: 22px;
    padding: 0 8px;
    font-size: 11px;
  }

  .path-line {
    font-size: 11px;
    color: var(--text-3);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .gh-right {
    flex: none;
  }

  /* Tab pill count */
  .tablist button {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }

  .tab-pill {
    font-size: 10.5px;
    padding: 1px 6px;
    border-radius: var(--r-full);
    background: var(--fill-2);
    color: var(--text-2);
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

  /* DLSS Files compare */
  .dlss-compare {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--s-3);
  }

  .compare-card {
    padding: var(--s-4);
    border-radius: var(--r-lg);
    display: grid;
    gap: 6px;
    align-content: start;
  }

  .cc-head {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .compare-card h3 {
    font-family: var(--font-body);
    font-size: var(--t-callout);
    font-weight: 650;
    letter-spacing: 0;
    text-transform: none;
    color: var(--text-1);
  }

  .dl-panel {
    padding: var(--s-4) var(--s-5);
    border-radius: var(--r-lg);
  }

  .dl-title {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    font-weight: 500;
  }

  .libs-list {
    display: grid;
    gap: var(--s-3);
  }

  .lib-panel {
    padding: var(--s-5);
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
    font-weight: 650;
    letter-spacing: 0;
    text-transform: none;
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
    gap: var(--s-4);
    flex-wrap: wrap;
    padding-top: var(--s-3);
    border-top: var(--stroke-w) solid var(--hairline);
  }

  .picker-col {
    display: grid;
    gap: 6px;
  }

  .label {
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-3);
  }

  .empty-panel {
    padding: var(--s-8) var(--s-5);
    border-radius: var(--r-xl);
  }

  /* Presets & 2-Pane Config Explorer */
  .preset-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-4);
    flex-wrap: wrap;
    padding: var(--s-4) var(--s-5);
    border-radius: var(--r-lg);
  }

  .preset-bar strong {
    font-size: var(--t-callout);
    color: var(--text-1);
    display: block;
  }

  .config-explorer {
    padding: var(--s-5);
    border-radius: var(--r-xl);
    display: grid;
    gap: var(--s-4);
  }

  .ce-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--s-3);
  }

  .ce-head h3 {
    font-family: var(--font-body);
    font-size: var(--t-headline);
    font-weight: 650;
    letter-spacing: 0;
    text-transform: none;
  }

  .ce-empty {
    padding: var(--s-3) 0;
  }

  .ce-grid {
    display: grid;
    grid-template-columns: 260px minmax(0, 1fr);
    gap: var(--s-4);
    align-items: start;
  }

  .ce-files {
    display: grid;
    gap: 6px;
  }

  .ce-file-btn {
    padding: 10px 12px;
    border-radius: var(--r-md);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
    display: grid;
    gap: 5px;
    text-align: left;
  }

  .ce-file-btn:hover {
    background: var(--fill-2);
  }

  .ce-file-btn.is-active {
    background: var(--accent-soft);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--accent-line);
  }

  .ce-file-top {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .ce-fmt {
    height: 18px;
    padding: 0 6px;
    font-size: 10px;
  }

  .ce-size {
    margin-left: auto;
    font-size: 11px;
    color: var(--text-3);
  }

  .ce-file-path {
    font-size: 11.5px;
    color: var(--text-1);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .ce-editor {
    display: grid;
    gap: var(--s-3);
    min-width: 0;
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
    font-size: var(--t-caption);
    flex: 1 1 200px;
    max-width: 280px;
    padding: 0 12px;
  }

  .ce-tbl-wrap {
    max-height: 420px;
    overflow-y: auto;
  }

  .kv-tbl td {
    padding: 6px 10px;
    font-size: var(--t-caption);
  }

  .kv-tbl tr.is-dirty {
    background: var(--accent-soft);
  }

  .kv-input {
    height: 30px;
    font-size: var(--t-caption);
    padding: 0 8px;
  }

  .ce-pick-note {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: var(--s-8) var(--s-4);
    border-radius: var(--r-md);
    background: var(--fill);
  }

  /* Launch Pipeline */
  .pipeline-card,
  .launch-panel,
  .env-panel {
    padding: var(--s-5);
    border-radius: var(--r-xl);
    display: grid;
    gap: var(--s-4);
  }

  .pipeline-card h3,
  .launch-head h3,
  .env-head h3 {
    font-family: var(--font-body);
    font-size: var(--t-headline);
    font-weight: 650;
    letter-spacing: 0;
    text-transform: none;
  }

  .pipeline {
    display: flex;
    align-items: center;
    gap: var(--s-2);
    flex-wrap: wrap;
  }

  .pipe-step {
    flex: 1 1 140px;
    padding: 12px 14px;
    border-radius: var(--r-md);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
    display: grid;
    gap: 3px;
  }

  .pipe-step.is-lit {
    box-shadow: inset 0 0 0 var(--stroke-w) var(--accent-line);
  }

  .pipe-step.is-ok {
    background: var(--success-soft);
    box-shadow: inset 0 0 0 var(--stroke-w) color-mix(in oklab, var(--success) 40%, transparent);
  }

  .pipe-step.is-warn {
    background: var(--warning-soft);
    box-shadow: inset 0 0 0 var(--stroke-w) color-mix(in oklab, var(--warning) 40%, transparent);
  }

  .pipe-num {
    font-size: 10.5px;
    color: var(--text-3);
  }

  .pipe-step strong {
    font-size: var(--t-callout);
    color: var(--text-1);
  }

  .pipe-arrow {
    color: var(--text-3);
    display: inline-grid;
    place-items: center;
  }

  .launch-head,
  .env-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--s-4);
    flex-wrap: wrap;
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
    padding: 8px 8px 8px 14px;
    border-radius: var(--r-md);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
  }

  .copy-row code {
    font-size: var(--t-caption);
    color: var(--text-1);
  }

  .env-tbl td {
    font-size: var(--t-caption);
    word-break: break-word;
  }

  .env-val {
    color: var(--accent-text);
    font-weight: 600;
  }

  .env-orig {
    height: 20px;
    padding: 0 7px;
    font-size: 10.5px;
  }

  @media (max-width: 820px) {
    .dlss-compare,
    .ce-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
