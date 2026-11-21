<script lang="ts">
  interface Props {
    values: number[]
    min?: number
    max?: number
    height?: number
    color?: string
    secondaryValues?: number[]
    secondaryColor?: string
  }

  let {
    values,
    min = 0,
    max = 100,
    height = 84,
    color = 'var(--accent)',
    secondaryValues,
    secondaryColor = 'var(--info)',
  }: Props = $props()

  const width = 320
  const padY = 8
  const uid = Math.random().toString(36).slice(2, 9)

  function buildPath(data: number[], lo: number, hi: number): { line: string; area: string; last: { x: number; y: number } | null } {
    if (data.length === 0) return { line: '', area: '', last: null }
    const span = Math.max(1e-6, hi - lo)
    const count = Math.max(data.length, 2)
    const pts = data.map((v, i) => {
      const x = data.length === 1 ? width : (i / (count - 1)) * width
      const norm = Math.max(0, Math.min(1, (v - lo) / span))
      const y = height - padY - norm * (height - padY * 2)
      return { x, y }
    })

    if (pts.length === 1) {
      const p = pts[0]
      return {
        line: `M 0 ${p.y} L ${width} ${p.y}`,
        area: `M 0 ${height} L 0 ${p.y} L ${width} ${p.y} L ${width} ${height} Z`,
        last: p,
      }
    }

    let d = `M ${pts[0].x.toFixed(1)} ${pts[0].y.toFixed(1)}`
    for (let i = 0; i < pts.length - 1; i++) {
      const p0 = pts[Math.max(0, i - 1)]
      const p1 = pts[i]
      const p2 = pts[i + 1]
      const p3 = pts[Math.min(pts.length - 1, i + 2)]
      const cp1x = p1.x + (p2.x - p0.x) / 6
      const cp1y = Math.max(padY, Math.min(height - padY, p1.y + (p2.y - p0.y) / 6))
      const cp2x = p2.x - (p3.x - p1.x) / 6
      const cp2y = Math.max(padY, Math.min(height - padY, p2.y - (p3.y - p1.y) / 6))
      d += ` C ${cp1x.toFixed(1)} ${cp1y.toFixed(1)}, ${cp2x.toFixed(1)} ${cp2y.toFixed(1)}, ${p2.x.toFixed(1)} ${p2.y.toFixed(1)}`
    }

    const last = pts[pts.length - 1]
    const area = `${d} L ${last.x.toFixed(1)} ${height} L ${pts[0].x.toFixed(1)} ${height} Z`
    return { line: d, area, last }
  }

  const primary = $derived(buildPath(values, min, max))
  const secondary = $derived(secondaryValues ? buildPath(secondaryValues, min, max) : null)
</script>

<div class="sparkline" style="height: {height}px">
  <svg viewBox="0 0 {width} {height}" preserveAspectRatio="none" aria-hidden="true">
    <defs>
      <linearGradient id="spark-grad-{uid}" x1="0" y1="0" x2="0" y2="1">
        <stop offset="0%" stop-color={color} stop-opacity="0.34" />
        <stop offset="100%" stop-color={color} stop-opacity="0.0" />
      </linearGradient>
    </defs>

    <!-- Subtle horizontal reference grid -->
    <line x1="0" y1={height * 0.25} x2={width} y2={height * 0.25} stroke="var(--divider)" stroke-dasharray="3 4" />
    <line x1="0" y1={height * 0.5} x2={width} y2={height * 0.5} stroke="var(--divider)" stroke-dasharray="3 4" />
    <line x1="0" y1={height * 0.75} x2={width} y2={height * 0.75} stroke="var(--divider)" stroke-dasharray="3 4" />

    {#if secondary && secondary.line}
      <path d={secondary.line} fill="none" stroke={secondaryColor} stroke-width="1.6" stroke-opacity="0.7" vector-effect="non-scaling-stroke" />
    {/if}

    {#if primary.area}
      <path d={primary.area} fill="url(#spark-grad-{uid})" />
      <path d={primary.line} fill="none" stroke={color} stroke-width="2" vector-effect="non-scaling-stroke" />
    {/if}
  </svg>

  {#if primary.last}
    <span
      class="dot"
      style="left: {(primary.last.x / width) * 100}%; top: {(primary.last.y / height) * 100}%; background: {color}; box-shadow: 0 0 10px {color}"
    ></span>
  {/if}
</div>

<style>
  .sparkline {
    position: relative;
    width: 100%;
    overflow: hidden;
    border-radius: var(--radius-xs);
  }

  svg {
    display: block;
    width: 100%;
    height: 100%;
  }

  .dot {
    position: absolute;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    transform: translate(-50%, -50%);
    pointer-events: none;
  }
</style>
