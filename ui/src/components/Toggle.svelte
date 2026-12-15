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

<button
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={ariaLabel}
  {disabled}
  class="switch"
  onclick={toggle}
>
  <span class="knob"></span>
</button>
