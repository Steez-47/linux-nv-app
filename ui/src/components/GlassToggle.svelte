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
  class="glass-toggle"
  class:checked
  onclick={toggle}
>
  <span class="track-glow"></span>
  <span class="knob">
    <span class="knob-sheen"></span>
  </span>
</button>

<style>
  .glass-toggle {
    position: relative;
    display: inline-flex;
    align-items: center;
    width: 44px;
    height: 25px;
    padding: 3px;
    border-radius: 999px;
    border: 1px solid var(--glass-border);
    background: var(--surface-input);
    cursor: pointer;
    flex-shrink: 0;
    box-shadow: 0 2px 6px -2px rgb(0 0 0 / 0.35) inset;
    transition:
      background var(--dur-med) var(--ease-out),
      border-color var(--dur-med) var(--ease-out),
      box-shadow var(--dur-med) var(--ease-out),
      transform var(--dur-fast) var(--ease-spring);
  }

  .glass-toggle:active:not(:disabled) {
    transform: scale(0.95);
  }

  .glass-toggle:disabled {
    opacity: 0.42;
    cursor: not-allowed;
  }

  .glass-toggle.checked {
    background: rgb(var(--accent-rgb) / 0.85);
    border-color: rgb(255 255 255 / 0.35);
    box-shadow:
      0 1px 0 0 rgb(255 255 255 / 0.3) inset,
      0 0 18px -4px rgb(var(--accent-rgb) / 0.72);
  }

  .track-glow {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    background: linear-gradient(180deg, rgb(255 255 255 / 0.16), transparent 60%);
    pointer-events: none;
  }

  .knob {
    position: relative;
    width: 17px;
    height: 17px;
    border-radius: 999px;
    background: linear-gradient(180deg, #ffffff 0%, #e7edf5 100%);
    box-shadow:
      0 2px 6px rgb(0 0 0 / 0.35),
      0 1px 0 rgb(255 255 255 / 0.9) inset;
    transform: translateX(0);
    transition:
      transform var(--dur-med) var(--ease-spring),
      width var(--dur-fast) var(--ease-out);
  }

  .glass-toggle:active:not(:disabled) .knob {
    width: 21px;
  }

  .glass-toggle.checked .knob {
    transform: translateX(19px);
  }

  .glass-toggle.checked:active:not(:disabled) .knob {
    transform: translateX(15px);
  }

  .knob-sheen {
    position: absolute;
    top: 2px;
    left: 3px;
    right: 3px;
    height: 5px;
    border-radius: 999px;
    background: linear-gradient(180deg, rgb(255 255 255 / 0.9), transparent);
  }
</style>
