<script lang="ts">
  interface Props {
    checked: boolean
    disabled?: boolean
    ariaLabel?: string
    onchange?: (value: boolean) => void
  }

  let { checked, disabled = false, ariaLabel = 'Toggle', onchange }: Props = $props()

  function toggle() {
    if (disabled) return
    onchange?.(!checked)
  }
</script>

<!-- STZ 2.1.01 · Switch -->
<button
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={ariaLabel}
  {disabled}
  class="switch switch--sm"
  onclick={toggle}
>
  <span class="knob"></span>
</button>
