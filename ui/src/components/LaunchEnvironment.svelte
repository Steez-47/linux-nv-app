<script lang="ts">
  import type { LaunchPreview } from '../lib/types'

  let { preview }: { preview: LaunchPreview } = $props()
</script>

{#if preview.wrappers.length}
  <div class="wrappers">
    <span>Launch wrappers</span>
    <code>{preview.wrappers.join(' ')}</code>
  </div>
{/if}

{#if preview.env.length}
  <table class="tbl selectable">
    <thead><tr><th>Variable</th><th>Value</th><th>Source</th></tr></thead>
    <tbody>
      {#each preview.env as item (item.key)}
        <tr>
          <td><code>{item.key}</code></td>
          <td><code>{item.value}</code></td>
          <td>{item.sourceControl ?? '—'}</td>
        </tr>
      {/each}
    </tbody>
  </table>
{:else}
  <p class="caption">No environment variables to export.</p>
{/if}

<style>
  .wrappers { margin: 12px 0; display: flex; flex-wrap: wrap; gap: 12px; font-weight: 500; }
  code { color: var(--text-1); }
  table { table-layout: fixed; }
  th:first-child { width: 48%; }
  td { color: var(--text-2); overflow-wrap: anywhere; }
</style>
