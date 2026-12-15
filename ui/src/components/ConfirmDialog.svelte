<script lang="ts">
  import Modal from './Modal.svelte'

  interface Props {
    title: string
    message: string
    action: string
    onconfirm: () => void | Promise<void>
  }

  let { confirmation = $bindable() }: { confirmation: Props | null } = $props()
  let working = $state(false)

  async function confirm() {
    if (!confirmation || working) return
    working = true
    try {
      await confirmation.onconfirm()
    } finally {
      working = false
      confirmation = null
    }
  }
</script>

{#if confirmation}
  <Modal open title={confirmation.title} busy={working} onclose={() => (confirmation = null)}>
    <p>{confirmation.message}</p>
    {#snippet actions()}
      <button class="btn" disabled={working} onclick={() => (confirmation = null)}>Cancel</button>
      <button class="btn btn--filled" disabled={working} onclick={confirm}>
        {working ? 'Working…' : confirmation?.action}
      </button>
    {/snippet}
  </Modal>
{/if}
