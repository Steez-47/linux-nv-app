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
    background: linear-gradient(
      90deg,
      var(--surface-subtle) 0%,
      var(--glass-bg-hover) 50%,
      var(--surface-subtle) 100%
    );
    background-size: 200% 100%;
    animation: shimmer 1.5s linear infinite;
  }

  :root[data-reduce-motion="true"] .skeleton {
    animation: none;
  }
</style>
