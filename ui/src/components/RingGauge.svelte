<script lang="ts">
  interface Props {
    value: number | null
    max: number
    min?: number
    display: string
    unit?: string
    label: string
    sublabel?: string
    tone?: 'accent' | 'info' | 'warning' | 'danger' | 'success'
    size?: number
  }

  let {
    value,
    max,
    min = 0,
    display,
    unit = '',
    label,
    sublabel = '',
    tone = 'accent',
    size = 112,
  }: Props = $props()

  const stroke = 8
  const radius = $derived((size - stroke) / 2)
  const circumference = $derived(2 * Math.PI * radius)
  const ratio = $derived(
    value == null || max <= min ? 0 : Math.max(0, Math.min(1, (value - min) / (max - min))),
  )
  // 260-degree arc for sleek instrument aesthetic
  const arcFraction = 260 / 360
  const arcLength = $derived(circumference * arcFraction)
  const dashOffset = $derived(arcLength * (1 - ratio))

  const colorVar = $derived(
    tone === 'danger'
      ? 'var(--danger)'
      : tone === 'warning'
        ? 'var(--warning)'
        : tone === 'info'
          ? 'var(--info)'
          : tone === 'success'
            ? 'var(--success)'
            : 'var(--accent)',
  )
</script>

<div class="gauge-wrap">
  <div class="ring" style="width: {size}px; height: {size}px">
    <svg width={size} height={size} viewBox="0 0 {size} {size}" aria-hidden="true">
      <g transform="rotate(140 {size / 2} {size / 2})">
        <circle
          cx={size / 2}
          cy={size / 2}
          r={radius}
          fill="none"
          stroke="var(--surface-pill)"
          stroke-width={stroke}
          stroke-dasharray="{arcLength} {circumference}"
          stroke-linecap="round"
        />
        <circle
          class="arc arc-glow"
          cx={size / 2}
          cy={size / 2}
          r={radius}
          fill="none"
          stroke={colorVar}
          stroke-width={stroke + 6}
          stroke-opacity="0.16"
          stroke-dasharray="{arcLength} {circumference}"
          stroke-dashoffset={dashOffset}
          stroke-linecap="round"
        />
        <circle
          class="arc"
          cx={size / 2}
          cy={size / 2}
          r={radius}
          fill="none"
          stroke={colorVar}
          stroke-width={stroke}
          stroke-dasharray="{arcLength} {circumference}"
          stroke-dashoffset={dashOffset}
          stroke-linecap="round"
        />
      </g>
    </svg>

    <div class="center">
      <div class="val mono">
        {display}{#if unit}<span class="unit">{unit}</span>{/if}
      </div>
      <div class="lbl">{label}</div>
    </div>
  </div>
  {#if sublabel}
    <div class="sublabel mono">{sublabel}</div>
  {/if}
</div>

<style>
  .gauge-wrap {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    contain: layout paint;
  }

  .ring {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .arc {
    transition:
      stroke-dashoffset var(--dur-med) var(--ease-out),
      stroke var(--dur-med) var(--ease-out);
  }

  .center {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding-top: 4px;
  }

  .val {
    font-size: 21px;
    font-weight: 680;
    letter-spacing: -0.03em;
    color: var(--text);
    line-height: 1.1;
  }

  .unit {
    font-size: 11px;
    font-weight: 520;
    color: var(--text-2);
    margin-left: 1px;
  }

  .lbl {
    margin-top: 3px;
    font-size: 11px;
    font-weight: 560;
    color: var(--text-2);
    letter-spacing: 0.01em;
  }

  .sublabel {
    font-size: 11px;
    color: var(--text-3);
    text-align: center;
  }
</style>
