import { Activity, Gamepad2, Layers3, PanelsTopLeft, SlidersHorizontal } from '@lucide/svelte'
import type { NavPage } from './stores/app.svelte'

export const sections: { id: NavPage; label: string; icon: typeof Activity }[] = [
  { id: 'dashboard', label: 'Overview', icon: Activity },
  { id: 'games', label: 'Games', icon: Gamepad2 },
  { id: 'dlss-global', label: 'Global profile', icon: Layers3 },
  { id: 'gpu-tuning', label: 'GPU tuning', icon: SlidersHorizontal },
  { id: 'overlay', label: 'Overlay', icon: PanelsTopLeft },
]
