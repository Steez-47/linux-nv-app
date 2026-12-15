<script lang="ts" generics="T">
  interface Props {
    options: { value: T; label: string; description?: string }[]
    value: T
    disabled?: boolean
    size?: 'sm' | 'md'
    ariaLabel: string
    onchange: (value: T) => void
  }

  let { options, value, disabled = false, size = 'md', ariaLabel, onchange }: Props = $props()
  const selected = $derived(options.findIndex((o) => JSON.stringify(o.value) === JSON.stringify(value)))

  function navigate(event: KeyboardEvent, index: number) {
    const forward = ['ArrowRight', 'ArrowDown'].includes(event.key)
    if (!forward && !['ArrowLeft', 'ArrowUp'].includes(event.key)) return
    event.preventDefault()
    const next = (index + (forward ? 1 : -1) + options.length) % options.length
    const group = (event.currentTarget as HTMLButtonElement).parentElement!
    group.querySelectorAll('button')[next].focus()
    onchange(options[next].value)
  }
</script>

<div class="segments" class:small={size === 'sm'} role="radiogroup" aria-label={ariaLabel}>
  {#each options as opt, i}
    <button type="button" role="radio" aria-checked={selected === i} tabindex={i === Math.max(selected, 0) ? 0 : -1}
      {disabled} title={opt.description ?? opt.label} onkeydown={(e) => navigate(e, i)}
      onclick={() => { if (i !== selected) onchange(opt.value) }}>
      {opt.label}
    </button>
  {/each}
</div>

<style>
  .segments {
    flex: none; display: inline-flex; gap: 2px; padding: 2px;
    border-radius: 6px; border: 1px solid var(--hairline);
    background: var(--rail);
  }
  button {
    height: 30px; border-radius: 4px; padding: 0 13px;
    font-size: 13px; font-weight: 510; color: var(--text-2); white-space: nowrap;
  }
  .small button { height: 26px; padding-inline: 11px; font-size: 12px; }
  button:hover { background: var(--fill); color: var(--text-1); }
  button[aria-checked="true"] { background: var(--fill-2); color: var(--text-1); box-shadow: inset 0 0 0 1px var(--hairline); }
</style>
