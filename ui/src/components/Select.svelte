<script lang="ts" generics="T">
  import { Check, ChevronDown } from '@lucide/svelte'
  import { tick } from 'svelte'

  interface Props {
    options: { value: T; label: string; description?: string }[]
    value: T
    disabled?: boolean
    placeholder?: string
    ariaLabel?: string
    onchange: (value: T) => void
  }

  let { options, value, disabled = false, placeholder = 'Select…', ariaLabel = 'Select option', onchange }: Props = $props()
  const uid = $props.id()
  let trigger: HTMLButtonElement
  let list: HTMLDivElement
  let open = $state(false)
  let highlighted = $state(0)
  const selected = $derived(options.findIndex((o) => JSON.stringify(o.value) === JSON.stringify(value)))
  let prefix = ''
  let typedAt = 0

  function position() {
    const rect = trigger.getBoundingClientRect()
    const below = window.innerHeight - rect.bottom - 12
    const above = rect.top - 12
    const flip = below < Math.min(305, list.scrollHeight) && above > below
    list.style.minWidth = `${rect.width}px`
    list.style.maxHeight = `${Math.min(305, flip ? above : below)}px`
    list.style.top = `${flip ? rect.top - list.offsetHeight - 5 : rect.bottom + 5}px`
    list.style.left = `${Math.max(6, rect.right - list.offsetWidth)}px`
  }

  async function highlight(i: number) {
    highlighted = Math.max(0, Math.min(options.length - 1, i))
    await tick()
    if (open) list.children[highlighted]?.scrollIntoView({ block: 'nearest' })
  }

  function show() {
    if (disabled || open || !options.length) return
    trigger.focus({ preventScroll: true })
    open = true
    list.showPopover()
    position()
    void highlight(selected)
  }

  function hide() {
    if (open) list.hidePopover()
    open = false
  }

  function choose(i: number) {
    hide()
    if (i !== selected && options[i]) onchange(options[i].value)
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === 'Tab') return hide()
    if (e.key === 'Escape' && open) hide()
    else if (e.key === 'Enter' || e.key === ' ') {
      if (open) choose(highlighted)
      else show()
    } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      if (!open) show()
      else void highlight(highlighted + (e.key === 'ArrowDown' ? 1 : -1))
    } else if (e.key === 'Home' || e.key === 'End') {
      show()
      void highlight(e.key === 'Home' ? 0 : options.length - 1)
    } else if (!e.ctrlKey && !e.altKey && !e.metaKey && e.key.length === 1) {
      show()
      const now = Date.now()
      prefix = (now - typedAt < 750 ? prefix : '') + e.key.toLowerCase()
      typedAt = now
      const found = options.findIndex((o) => o.label.toLowerCase().startsWith(prefix))
      if (found !== -1) void highlight(found)
    } else return
    e.preventDefault()
    e.stopPropagation()
  }

  $effect(() => {
    if (!open) return
    if (disabled || !options.length) return hide()
    const onOutside = (event: Event) => {
      if (event.target instanceof Node && !trigger.contains(event.target) && !list.contains(event.target)) hide()
    }
    window.addEventListener('resize', position)
    window.addEventListener('pointerdown', onOutside, true)
    window.addEventListener('scroll', onOutside, true)
    window.addEventListener('focusin', onOutside)
    return () => {
      window.removeEventListener('resize', position)
      window.removeEventListener('pointerdown', onOutside, true)
      window.removeEventListener('scroll', onOutside, true)
      window.removeEventListener('focusin', onOutside)
    }
  })
</script>

<div class="select">
  <button type="button" class="select-trigger" bind:this={trigger} role="combobox"
    aria-controls={uid} aria-label={ariaLabel} aria-expanded={open}
    aria-activedescendant={open ? `${uid}-${highlighted}` : undefined}
    disabled={disabled || !options.length} onkeydown={onKey} onclick={() => open ? hide() : show()}>
    <span class="value">{options[selected]?.label ?? placeholder}</span>
    <ChevronDown size={15} />
  </button>
  <div class="options" popover="manual" bind:this={list} id={uid} role="listbox" aria-label={ariaLabel}>
    {#each options as opt, i}
      <button type="button" role="option" id="{uid}-{i}" aria-selected={i === selected} tabindex="-1"
        class:active={highlighted === i} onpointermove={() => (highlighted = i)}
        onmousedown={(e) => e.preventDefault()} onclick={() => choose(i)}>
        <span>
          {opt.label}
          {#if opt.description}<small>{opt.description}</small>{/if}
        </span>
        {#if i === selected}<Check size={15} />{/if}
      </button>
    {/each}
  </div>
</div>

<style>
  .select { width: var(--select-width, 218px); max-width: 100%; }
  .value { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .options {
    position: fixed; inset: auto; margin: 0; padding: 4px;
    width: max-content; max-width: min(340px, calc(100vw - 14px));
    overflow-y: auto;
    overscroll-behavior: contain;
    background: var(--popup);
    border: 1px solid var(--edge);
    color: var(--text-1);
    border-radius: 8px;
    box-shadow: var(--shadow-3);
  }
  .options button {
    width: 100%; font-size: 13px; min-height: 32px; display: flex;
    align-items: center; justify-content: space-between; gap: 10px; padding: 7px 10px;
    border-radius: 4px; text-align: left; font-weight: 500;
  }
  .options button.active { background: var(--fill-2); }
  .options button[aria-selected="true"] { color: var(--accent); }
  .options small { display: block; color: var(--text-2); font-weight: 410; line-height: 1.4; margin-top: 2px; font-size: 11.5px; }
</style>
