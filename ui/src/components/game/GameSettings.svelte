<script lang="ts">
  import { FileCode2, Info, RotateCcw, Save } from '@lucide/svelte'
  import { onMount, type ComponentProps } from 'svelte'
  import { api, errorMessage } from '../../lib/api'
  import { app } from '../../lib/stores/app.svelte'
  import { toasts } from '../../lib/stores/toasts.svelte'
  import type { Control, ConfigFile, ConfigEdit, ConfigEntry, Json } from '../../lib/types'
  import ConfirmDialog from '../ConfirmDialog.svelte'
  import ControlWorkspace from '../ControlWorkspace.svelte'
  import Skeleton from '../Skeleton.svelte'

  let { gameId }: { gameId: string } = $props()
  let loading = $state(true)
  let confirmation = $state<ComponentProps<typeof ConfirmDialog>['confirmation']>(null)
  let curatedControls = $state<Control[]>([])
  let presets = $state<string[]>([])
  let configFiles = $state<ConfigFile[]>([])
  let activeFileId = $state<string | null>(null)
  let configEntries = $state<ConfigEntry[]>([])
  let configDrafts = $state<Record<string, string>>({})
  let configFilter = $state('')
  let loadingEntries = $state(false)
  let savingConfig = $state(false)
  const activeConfigFile = $derived(configFiles.find((f) => f.id === activeFileId) ?? null)

  onMount(async () => {
    try {
      const [controls, options, files] = await Promise.all([
        api.gameSettings(gameId).catch(() => []),
        api.gamePresets(gameId).catch(() => []),
        api.gameConfigFiles(gameId),
      ])
      curatedControls = controls
      presets = options
      configFiles = files
      if (files.length) void selectConfigFile(files[0].id)
    } catch (e) {
      toasts.error(errorMessage(e))
    } finally {
      loading = false
    }
  })

  function guard(proceed: () => void) {
    if (!dirtyEdits.length) return proceed()
    confirmation = {
      title: 'Discard file edits?',
      message: 'You have unsaved changes in this file.',
      action: 'Discard changes',
      onconfirm: proceed,
    }
  }

  $effect(() => {
    if (dirtyEdits.length) return app.guardEdits(guard)
  })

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
      configEntries = []
      const entries = await api.configRead(gameId, fileId)
      if (fileId === activeFileId) configEntries = entries
    } catch (e) {
      toasts.error(errorMessage(e))
    } finally {
      if (fileId === activeFileId) loadingEntries = false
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
    const count = dirtyEdits.length
    savingConfig = true
    try {
      configEntries = await api.configWrite(gameId, activeFileId, dirtyEdits)
      configDrafts = {}
      configFiles = await api.gameConfigFiles(gameId)
      toasts.success(`Saved ${count} config change${count > 1 ? 's' : ''}`)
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
</script>

<ConfirmDialog bind:confirmation />
{#if loading}
  <div class="skel-panel"><Skeleton height="90px" /></div>
{:else}
<div class="tab-panel">
  {#if presets.length > 0}
    <div class="preset-bar">
      <div>
        <strong>Quick quality presets</strong>
        <p class="caption">Applies curated graphics values directly to this game’s config file (automatic backup created).</p>
      </div>
      <div class="row">
        {#each presets as p}
          <button type="button" class="btn btn--secondary btn--sm" onclick={() => handleApplyPreset(p)}>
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
      onchange={handleCuratedChange}
    />
  {:else}
    <div class="banner tone-info">
      <Info size={16} />
      <div>
        <strong>Use the file editor for this game</strong>
        <p>You can still browse and safely edit any discovered INI / XML / JSON / CFG config files below.</p>
      </div>
    </div>
  {/if}

  <!-- 2-Pane Raw Config File Explorer -->
  <section class="config-explorer">
    <div class="ce-head">
      <div>
        <h3>Configuration files</h3>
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
              class="ce-file-btn"
              class:is-active={active}
              disabled={savingConfig} onclick={() => { if (!active) guard(() => void selectConfigFile(file.id)) }}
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
                aria-label="Filter file entries" placeholder="Filter keys or sections…"
                bind:value={configFilter}
              />
              <div class="row">
                {#if activeConfigFile.hasBackup}
                  <button
                    type="button"
                    class="btn btn--secondary btn--sm"
                    disabled={savingConfig} onclick={() => { confirmation = { title: 'Restore backup?', message: 'Replace this configuration file and any unsaved edits with the backup?', action: 'Restore backup', onconfirm: () => handleRestoreConfig(activeFileId!) } }}
                  >
                    <RotateCcw size={13} />
                    <span>Restore backup</span>
                  </button>
                {/if}
                <button
                  type="button"
                  class="btn btn--filled btn--sm"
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
                            class="input kv-input mono" aria-label={entry.key} disabled={savingConfig}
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
{/if}

<style>
  .tab-panel { padding: 16px 0; }
  .config-explorer { margin-top: 18px; border-top: 1px solid var(--hairline); }
  .kv-tbl { table-layout: fixed; overflow-wrap: anywhere; }
  .kv-input { width: 100%; }
  .preset-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-4);
    flex-wrap: wrap;
    padding: 0;
    border-radius: var(--r-lg);
  }

  .preset-bar strong {
    font-size: var(--t-callout);
    color: var(--text-1);
    display: block;
  }

  .config-explorer {
    padding: 20px 0;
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
    grid-template-columns: minmax(0, 26%) minmax(0, 1fr);
    gap: var(--s-4);
    align-items: start;
  }

  .ce-files {
    grid-template-columns: minmax(0, 1fr);
    display: grid;
    gap: 6px;
  }

  .ce-file-btn {
    padding: 10px 12px;
    border-bottom: 1px solid var(--hairline);
    grid-template-columns: minmax(0, 1fr);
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
</style>
