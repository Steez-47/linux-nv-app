import { BundleType, getBundleType, getVersion } from '@tauri-apps/api/app'
import { openUrl } from '@tauri-apps/plugin-opener'
import { relaunch } from '@tauri-apps/plugin-process'
import { check, type Update } from '@tauri-apps/plugin-updater'
import { version } from '../../../package.json'
import { errorMessage, isTauri } from '../api'
import { app } from './app.svelte'
import { toasts } from './toasts.svelte'

const RELEASES = 'https://github.com/Steez-47/linux-nv-app/releases/latest'
const formats: Partial<Record<BundleType, string>> = {
  [BundleType.AppImage]: 'AppImage',
  [BundleType.Deb]: 'DEB',
  [BundleType.Rpm]: 'RPM',
}

type Phase = 'idle' | 'checking' | 'current' | 'available' | 'downloading' | 'installing' | 'installed'

// Keep the native update handle and progress alive when Settings is closed.
class UpdateStore {
  version = $state(version)
  format = $state<string>()
  initialized = $state(false)
  phase = $state<Phase>('idle')
  release = $state.raw<Update | null>(null)
  installedVersion = $state('')
  lastCheck = $state<Date>()
  error = $state('')
  received = $state(0)
  total = $state<number>()
  busy = $derived(['checking', 'downloading', 'installing'].includes(this.phase))
  notice = $derived(this.phase === 'installed' ? 'Restart to finish' :
    this.phase === 'available' ? 'Update available' :
    this.phase === 'downloading' || this.phase === 'installing' ? 'Updating…' : '')

  async init() {
    if (isTauri) {
      this.version = await getVersion().catch(() => version)
      const type = await getBundleType().catch(() => null)
      if (type) this.format = formats[type]
    }
    this.initialized = true
    if (this.format && app.settings.checkAppUpdates) await this.checkNow()
  }

  async checkNow() {
    if (!this.format || this.busy || this.phase === 'installed') return
    this.phase = 'checking'
    this.error = ''
    const previous = this.release
    try {
      // The updater selects the installed Linux package format and compares SemVer.
      this.release = await check({ timeout: 15_000 })
      this.lastCheck = new Date()
      this.phase = this.release ? 'available' : 'current'
      await previous?.close().catch(() => {})
    } catch (e) {
      this.phase = previous ? 'available' : 'idle'
      this.error = 'Could not check GitHub for updates. Check your connection and try again.'
      console.warn('Update check failed', errorMessage(e))
    }
  }

  async install() {
    const release = this.release
    if (this.phase !== 'available' || !release) return
    this.error = ''
    this.received = 0
    this.total = undefined
    this.phase = 'downloading'
    try {
      await release.downloadAndInstall((event) => {
        if (this.phase !== 'downloading') return
        if (event.event === 'Started') this.total = event.data.contentLength
        if (event.event === 'Progress') this.received += event.data.chunkLength
        if (event.event === 'Finished') this.phase = 'installing'
      }, { timeout: 15 * 60_000 })
      this.installedVersion = release.version
      this.phase = 'installed'
      this.release = null
      await release.close().catch(() => {})
    } catch (e) {
      this.phase = 'available'
      const message = errorMessage(e)
      this.error = /signature|signed version|minisign/i.test(message)
        ? 'The signature could not be verified. NV Control did not install the update.'
        : 'Update failed. Retry the download or install the package from GitHub Releases.'
      console.warn('Update installation failed', message)
    }
  }

  restart() {
    if (this.phase !== 'installed') return
    app.closeSettings()
    app.withSavedEdits(() => {
      void relaunch().catch(() => toasts.error('Quit and reopen NV Control to finish updating.'))
    })
  }

  async openReleases() {
    if (!isTauri) {
      window.open(RELEASES, '_blank', 'noopener,noreferrer')
      return
    }
    try {
      await openUrl(RELEASES)
    } catch {
      this.error = 'Could not open the browser. Visit ' + RELEASES
    }
  }
}

export const updates = new UpdateStore()
