<script lang="ts">
  import { onMount } from 'svelte';
  import Dialog from '../patterns/Dialog.svelte';
  import Button from '../ui/Button.svelte';

  type Props = { onkeep: () => void; ondiscard: () => void };

  let { onkeep, ondiscard }: Props = $props();
  let dialog = $state<ReturnType<typeof Dialog>>();

  // Opens on mount; the browser focuses the first button, the safe choice. Escape keeps editing.
  onMount(() => dialog?.show());
</script>

<Dialog
  bind:this={dialog}
  size="sm"
  role="alertdialog"
  title="Discard unsaved changes?"
  lede="What you changed in this window has not been saved."
  onclose={onkeep}
>
  {#snippet footer()}
    <Button variant="ghost" onclick={() => dialog?.close()}>Keep editing</Button>
    <Button variant="primary" onclick={ondiscard}>Discard</Button>
  {/snippet}
</Dialog>
