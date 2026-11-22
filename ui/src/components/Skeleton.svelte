<script lang="ts">
  interface Props {
    width?: string
    height?: string
    radius?: string
  }

  let { width = '100%', height = '16px', radius = 'var(--radius-xs)' }: Props = $props()
</script>

<div class="skeleton" style="width: {width}; height: {height}; border-radius: {radius}" aria-hidden="true"></div>

<style>
  .skeleton {
    background: var(--surface-pill);
    animation: skeletonPulse 1.6s ease-in-out infinite;
  }

  :root[data-reduce-motion="true"] .skeleton {
    animation: none;
  }

  @media (prefers-reduced-motion: reduce) {
    .skeleton {
      animation: none;
    }
  }
</style>
