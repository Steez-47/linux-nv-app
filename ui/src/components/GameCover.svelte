<script lang="ts">
  import { imageSrc } from '../lib/api'
  import type { Game } from '../lib/types'

  let { game }: { game: Game } = $props()
  let failedUrl = $state<string | null>(null)
  const src = $derived(imageSrc(game.coverUrl))
  const initials = $derived(game.name.trim().split(/\s+/).slice(0, 2).map((part) => part[0]).join('').toUpperCase())
</script>

<span class="cover" aria-hidden="true">
  {#if src && failedUrl !== src}
    <img {src} alt="" loading="lazy" decoding="async" onerror={() => (failedUrl = src)} />
  {:else}
    <span>{initials}</span>
  {/if}
</span>

<style>
  .cover {
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
    overflow: hidden;
    border-radius: inherit;
    color: var(--text-2);
    font-weight: 650;
    background: repeating-linear-gradient(120deg, var(--fill) 0 1px, transparent 1px 6px), var(--surface);
  }
  img { width: 100%; height: 100%; object-fit: cover; min-height: 0; }
</style>
