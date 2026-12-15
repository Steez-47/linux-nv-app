<script lang="ts">
  import { ArrowDown, ArrowUp, ArrowUpRight, Search, SlidersHorizontal, X } from '@lucide/svelte'
  import { tick } from 'svelte'
  import GraphicsBoard from '../components/GraphicsBoard.svelte'
  import Modal from '../components/Modal.svelte'
  import PerformanceChart from '../components/PerformanceChart.svelte'
  import Segmented from '../components/Segmented.svelte'
  import Skeleton from '../components/Skeleton.svelte'
  import { app } from '../lib/stores/app.svelte'
  import { telemetry } from '../lib/stores/telemetry.svelte'
  import type { GpuProcess } from '../lib/types'

  const gpu = $derived(app.selectedGpu)
  const latest = $derived(telemetry.latest(app.selectedGpuIndex))
  const history = $derived(telemetry.history(app.selectedGpuIndex))
  const memory = $derived(latest?.memoryTotalMb ?? gpu?.memoryTotalMb)
  const specs = $derived([
    gpu?.architecture, memory ? `${Math.round(memory / 1024)} GB VRAM` : null,
    gpu?.driverVersion ? `Driver ${gpu.driverVersion}` : null,
    gpu?.cudaVersion ? `CUDA ${gpu.cudaVersion}` : null,
  ].filter(Boolean))
  let detailsOpen = $state(false)
  let searchOpen = $state(false)
  let query = $state('')
  let field = $state<HTMLInputElement>()
  let sortKey = $state<keyof GpuProcess>('usedMemoryMb')
  let descending = $state(true)

  const processes = $derived.by(() => {
    const q = query.trim().toLowerCase()
    return (latest?.processes ?? [])
      .filter((p) => p.name.toLowerCase().includes(q) || String(p.pid).includes(q))
      .sort((a, b) => {
        const left = a[sortKey]
        const right = b[sortKey]
        if (left === null || right === null) return Number(left === null) - Number(right === null)
        const result = typeof left === 'string' ? left.localeCompare(String(right)) : left - Number(right)
        return descending ? -result : result
      })
  })

  function sort(key: keyof GpuProcess) {
    descending = key === sortKey ? !descending : key === 'usedMemoryMb'
    sortKey = key
  }

  async function toggleSearch() {
    query = ''
    searchOpen = !searchOpen
    await tick()
    field?.focus()
  }

  function unit(value: number | null | undefined, suffix: string) {
    return value == null ? '—' : `${value.toLocaleString()}${suffix}`
  }

  const sensors = $derived([
    ['Graphics clock', unit(latest?.clockGraphicsMhz, ' MHz')],
    ['Memory clock', unit(latest?.clockMemoryMhz, ' MHz')],
    ['Video clock', unit(latest?.clockVideoMhz, ' MHz')],
    ['SM clock', unit(latest?.clockSmMhz, ' MHz')],
    ['Encode / decode', `${unit(latest?.encoderUtilPct, '%')} / ${unit(latest?.decoderUtilPct, '%')}`],
    ['Power limit', unit(latest?.powerLimitW, ' W')],
    ['Fans', latest?.fanSpeedPct.length ? latest.fanSpeedPct.map((f) => `${f}%`).join(' / ') : '—'],
    ['PCIe link', latest?.pcieGenCurrent ? `${latest.pcieGenCurrent}.0 × ${latest.pcieWidthCurrent ?? '—'}` : '—'],
    ['Performance state', latest?.pstate ?? '—'],
    ['Clock limits', latest ? latest.throttleReasons.join(', ') || 'None' : '—'],
  ])
</script>

{#snippet column(key: keyof GpuProcess, label: string, numeric = false)}
  <th class:num={numeric} aria-sort={sortKey === key ? (descending ? 'descending' : 'ascending') : 'none'}>
    <button onclick={() => sort(key)}>
      {label}
      {#if sortKey === key}
        {#if descending}<ArrowDown size={12} />{:else}<ArrowUp size={12} />{/if}
      {/if}
    </button>
  </th>
{/snippet}

{#if !app.ready}
  <div class="skel-panel">
    <Skeleton width="46%" height="32px" />
    <Skeleton width="52%" height="15px" />
    <Skeleton height="220px" />
  </div>
{:else if !gpu}
  <div class="empty">
    <div class="board"><GraphicsBoard /></div>
    <h1 class="page-title">No NVIDIA GPU detected</h1>
    <p>Check that the NVIDIA driver and NVML are installed. You can still manage game profiles and settings.</p>
    <button class="btn btn--secondary" onclick={() => app.openSettings('system')}>System details</button>
  </div>
{:else}
  <header class="hardware">
    <div class="identity">
      {#if app.gpus.length > 1}
        <Segmented options={app.gpus.map((g) => ({ value: g.index, label: `GPU ${g.index}` }))}
          value={app.selectedGpuIndex} size="sm" ariaLabel="Select GPU" onchange={(idx) => (app.selectedGpuIndex = idx)} />
      {:else}
        <div class="status">
          <span class="dot" class:ready={!!latest}></span>
          {latest ? `GPU ${gpu.index}` : 'Connecting'}
          {#if latest?.pstate}<span>{latest.pstate}</span>{/if}
          {#each latest?.throttleReasons ?? [] as reason}
            <span class:warning={reason !== 'Idle'}>{reason}</span>
          {/each}
        </div>
      {/if}
      <h1 class="selectable">{gpu.name.replace(/^NVIDIA\s+/i, '')}</h1>
      <div class="specs selectable">
        {#each specs as spec}<span>{spec}</span>{/each}
      </div>
    </div>
    <div class="board"><GraphicsBoard /></div>
  </header>

  {#key gpu.index}
    <PerformanceChart {history} {gpu} />
  {/key}

  <div class="below">
    <section class="processes" aria-label="GPU processes">
      <header class="section-head">
        <h2>GPU processes <span class="count tabular">{latest?.processes.length ?? '—'}</span></h2>
        {#if searchOpen}
          <div class="search has-value">
            <Search size={14} />
            <input type="search" aria-label="Filter processes" placeholder="Name or PID" bind:this={field}
              bind:value={query} onkeydown={(e) => { if (e.key === 'Escape') toggleSearch() }} />
            <button class="clear" aria-label="Close filter" onclick={toggleSearch}><X size={13} /></button>
          </div>
        {:else}
          <button class="icon-btn icon-btn--sm" title="Find a process" aria-label="Find a process" onclick={toggleSearch}>
            <Search size={15} />
          </button>
        {/if}
      </header>
      {#if processes.length}
        <table class="tbl selectable">
          <thead>
            <tr>
              {@render column('name', 'Process')}
              {@render column('pid', 'PID')}
              <th>VRAM share</th>
              {@render column('usedMemoryMb', 'Memory', true)}
            </tr>
          </thead>
          <tbody>
            {#each processes as p (p.pid)}
              {@const share = memory && p.usedMemoryMb != null ? p.usedMemoryMb / memory : null}
              <tr>
                <td title={p.name}>{p.name}</td>
                <td class="faint mono">{p.pid}</td>
                <td>
                  {#if share !== null}
                    <div class="progress" title="{(share * 100).toFixed(1)}% of total VRAM">
                      <span style:--p={Math.min(1, share)}></span>
                    </div>
                  {:else}—{/if}
                </td>
                <td class="num">{unit(p.usedMemoryMb, ' MB')}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      {:else}
        <p class="caption">{query ? 'No matching processes.' : 'No GPU processes reported by NVML.'}</p>
      {/if}
    </section>

    <section aria-label="Sensors">
      <header class="section-head">
        <h2>Sensors</h2>
        <button class="details" onclick={() => (detailsOpen = true)}>View all <ArrowUpRight size={13} /></button>
      </header>
      <dl class="selectable">
        {#each sensors.slice(0, 4) as [key, value]}
          <div><dt>{key}</dt><dd>{value}</dd></div>
        {/each}
      </dl>
    </section>
  </div>

  <Modal open={detailsOpen} title="GPU details" onclose={() => (detailsOpen = false)}>
    <h3>{gpu.name}</h3>
    <dl class="selectable">
      {#each sensors as [key, value]}
        <div><dt>{key}</dt><dd>{value}</dd></div>
      {/each}
      <div><dt>Memory capacity</dt><dd>{unit(memory, ' MB')}</dd></div>
      <div><dt>VBIOS</dt><dd>{gpu.vbiosVersion ?? '—'}</dd></div>
      <div><dt>PCI bus ID</dt><dd>{gpu.pciBusId || '—'}</dd></div>
      <div><dt>GPU UUID</dt><dd>{gpu.uuid || '—'}</dd></div>
    </dl>
    {#snippet actions()}
      <button class="btn" onclick={() => { detailsOpen = false; app.openSettings('telemetry') }}>Telemetry settings</button>
      <button class="btn btn--filled" onclick={() => app.navigate('gpu-tuning')}>
        <SlidersHorizontal size={14} />GPU tuning
      </button>
    {/snippet}
  </Modal>
{/if}

<style>
  .hardware {
    min-height: clamp(134px, 19vh, 184px);
    display: flex;
    align-items: center;
    justify-content: space-between;
    position: relative;
    isolation: isolate;
  }
  .identity { display: grid; gap: 8px; justify-items: start; padding: 14px 0; }
  .status, .specs { display: flex; align-items: center; flex-wrap: wrap; color: var(--text-3); }
  .status { font-size: 11px; line-height: 1.4; letter-spacing: .04em; font-weight: 580; gap: 8px; }
  .status span:not(.dot)::before { content: '/'; color: var(--edge); margin-right: 8px; }
  .warning { color: var(--warning); }
  .dot { width: 6px; height: 6px; background: var(--warning); border-radius: 50%; }
  .dot.ready { background: var(--success); }
  h1 { font-weight: 630; font-size: clamp(26px, 2.55vw, 35px); letter-spacing: -.041em; }
  .specs { font-size: 12.5px; color: var(--text-2); row-gap: 3px; }
  .specs span + span::before { content: '·'; margin: 0 10px; color: var(--text-3); }
  .hardware::before {
    content: '';
    position: absolute;
    inset: 0 calc(-1 * var(--gutter)) 0 46%;
    background: radial-gradient(circle, var(--edge) .8px, transparent 1px) center / 11px 11px;
    mask-image: radial-gradient(ellipse 62% 80% at 75% 35%, #000, transparent);
    z-index: -1;
  }
  .board { height: clamp(120px, 17.5vh, 170px); width: 32%; margin: 0 2% 0 0; flex: none; }
  .below {
    display: grid;
    grid-template-columns: minmax(0, 2.2fr) minmax(232px, 1fr);
    column-gap: clamp(24px, 3vw, 48px);
    border-top: 1px solid var(--hairline);
    padding: 15px 0 0;
  }
  .section-head { display: flex; align-items: center; justify-content: space-between; min-height: 30px; margin-bottom: 7px; }
  h2 { font-size: 15.5px; font-weight: 590; }
  .count { font-size: 13px; color: var(--text-3); margin-left: 5px; font-weight: 480; }
  .details, th button { display: inline-flex; gap: 5px; align-items: center; color: var(--text-3); font-size: 12px; }
  .details:hover, th button:hover { color: var(--text-1); }
  .search { width: 46%; height: 29px; }
  .search input { font-size: 12px; }
  table { table-layout: fixed; }
  .tbl th { padding-block: 8px; font-weight: 470; }
  th:first-child { width: 37%; }
  th:nth-child(2) { width: 17%; }
  th:last-child { width: 100px; }
  td { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .tbl td.mono { font-size: 11.5px; }
  .progress { height: 5px; }
  .progress span { opacity: .83; }
  dl > div { display: flex; align-items: baseline; justify-content: space-between; gap: 12px; padding: 8px 0; font-size: 12.5px; }
  dl > div + div { border-top: 1px solid var(--hairline); }
  dt { color: var(--text-2); }
  dd { color: var(--text-1); font-weight: 510; font-variant-numeric: tabular-nums; text-align: right; overflow-wrap: anywhere; }
  @media (max-width: 1050px), (max-height: 675px) {
    .hardware { min-height: 122px; }
    .specs { font-size: 12px; }
    .specs span + span::before { margin-inline: 7px; }
    .board { height: 112px; margin-right: 0; }
    .below { padding-top: 12px; grid-template-columns: minmax(0, 2fr) minmax(205px, 1fr); column-gap: 22px; }
    .tbl :is(th, td) { padding: 8px 5px; }
    th:first-child { width: 34%; }
    th:last-child { width: 88px; }
  }
</style>
