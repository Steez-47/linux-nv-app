<script lang="ts">
  interface Props {
    width?: string
    height?: string
    radius?: string
  }

  let { width = '100%', height = '16px', radius = 'var(--r-sm)' }: Props = $props()
</script>

<div class="sk-box" style="width: {width}; height: {height}; border-radius: {radius}" aria-hidden="true"></div>

<style>
  .sk-box {
    background: var(--fill-2);
    position: relative;
    overflow: hidden;
  }

  .sk-box::after {
    content: '';
    position: absolute;
    inset: 0;
    transform: translateX(-100%);
    background: linear-gradient(
      90deg,
      transparent,
      color-mix(in oklab, var(--text-1) 10%, transparent),
      transparent
    );
    animation: skShimmer 1.4s var(--ease-in-out) infinite;
  }

  @keyframes skShimmer {
    to {
      transform: translateX(100%);
    }
  }

  :root[data-motion='reduced'] .sk-box::after {
    animation: none;
  }
</style>
