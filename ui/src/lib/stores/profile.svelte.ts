import { onMount } from 'svelte'
import { api, errorMessage, events } from '../api'
import { resolveEffectiveValue } from '../controlCatalog'
import { GLOBAL_PROFILE_ID, type Control, type Json, type LaunchPreview } from '../types'
import { app } from './app.svelte'
import { toasts } from './toasts.svelte'

/** The main profile editors share the same launch preview and live overlay updates. */
export function useProfile(profileId: string) {
  const global = profileId === GLOBAL_PROFILE_ID
  let controls = $state.raw<Control[]>([])
  let inherited = $state.raw<Record<string, Json>>({})
  let preview = $state.raw<LaunchPreview | null>(null)
  let error = $state('')
  let hydrating = $state(true)
  let writes = $state(0)
  let revision = 0
  let queue = Promise.resolve()

  async function refresh() {
    const current = ++revision
    try {
      const [next, parent, env] = await Promise.all([
        api.profileControls(profileId),
        global ? [] : api.profileControls(GLOBAL_PROFILE_ID),
        api.launchPreview(profileId).catch(() => null),
      ])
      if (current !== revision) return
      controls = next
      inherited = Object.fromEntries(parent.map((c) => [c.id, c.value]))
      preview = env
      error = ''
    } catch (e) {
      if (current === revision) error = errorMessage(e)
    } finally {
      if (current === revision) hydrating = false
    }
  }

  function syncGame() {
    if (!global) void api.gameGet(profileId).then((g) => app.updateGame(g)).catch(() => {})
  }

  onMount(() => {
    void refresh()
    const subscription = events.onProfileChanged((id) => {
      if (writes || (id !== profileId && id !== GLOBAL_PROFILE_ID)) return
      void refresh()
      syncGame()
    })
    return () => { void subscription.then((unlisten) => unlisten()) }
  })

  // Serialize edits to a profile. A late response must not undo a newer choice.
  function save(operation: () => Promise<void>, success?: string) {
    revision++
    writes++
    queue = queue.then(async () => {
      try {
        await operation()
        if (success) toasts.success(success)
      } catch (e) {
        toasts.error(errorMessage(e))
      } finally {
        writes--
        if (!writes) {
          syncGame()
          await refresh()
        }
      }
    })
    return queue
  }

  function change(control: Control, value: Json) {
    controls = controls.map((c) => c.id === control.id ? { ...c, value, inherited: !global && value === null } : c)
    return save(async () => { await api.profileSetControl(profileId, control.id, value) })
  }

  const conflict = $derived(['nv.smoothMotion', 'dlss.fg.override'].every((id) => {
    const control = controls.find((c) => c.id === id)
    return control && resolveEffectiveValue(control, inherited)
  }))

  return {
    get controls() { return controls },
    get inherited() { return inherited },
    get preview() { return preview },
    get conflict() { return conflict },
    get error() { return error },
    get loading() { return hydrating },
    get saving() { return writes > 0 },
    change,
    refresh,
    applyPreset: (entries: [string, Json][], name: string) => save(async () => {
      for (const [id, value] of entries) await api.profileSetControl(profileId, id, value)
    }, `Applied “${name}”`),
    reset: () => save(async () => { await api.profileReset(profileId) }, global ? 'Global profile reset' : 'Game now inherits global settings'),
  }
}
