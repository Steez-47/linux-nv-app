<!-- Placeholder. Owner: Gemini Neon. -->
<script lang="ts">
  import { api } from './lib/api'
  const gpus = api.gpuList()
</script>
<main class="glass" style="margin:24px;padding:24px;border-radius:var(--radius-xl)">
  {#await gpus then list}{list[0]?.name}{/await}
</main>
