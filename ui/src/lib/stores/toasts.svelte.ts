export type ToastKind = 'success' | 'error' | 'info' | 'warning'

export interface ToastItem {
  id: number
  kind: ToastKind
  message: string
}

let nextId = 1

class ToastStore {
  items = $state<ToastItem[]>([])

  push(kind: ToastKind, message: string, durationMs = 3600) {
    const id = nextId++
    this.items = [...this.items.slice(-4), { id, kind, message }]
    if (durationMs > 0) {
      setTimeout(() => this.dismiss(id), durationMs)
    }
    return id
  }

  dismiss(id: number) {
    this.items = this.items.filter((t) => t.id !== id)
  }

  success(message: string) {
    return this.push('success', message, 3000)
  }

  error(message: string) {
    return this.push('error', message, 5200)
  }

  info(message: string) {
    return this.push('info', message, 3400)
  }

  warning(message: string) {
    return this.push('warning', message, 4600)
  }
}

export const toasts = new ToastStore()
