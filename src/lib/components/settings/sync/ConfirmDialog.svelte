<script lang="ts">
  import Dialog from '../../patterns/Dialog.svelte';
  import ProblemRow from '../../patterns/ProblemRow.svelte';
  import Button from '../../ui/Button.svelte';
  import type { EngineError } from '../../../types';

  type Props = {
    title: string;
    confirmLabel: string;
    /** What the confirm button runs; an error stays in the dialog, `null` closes it. */
    onconfirm: () => Promise<EngineError | null>;
  };

  let { title, confirmLabel, onconfirm }: Props = $props();

  let dialog = $state<Dialog>();
  let text = $state('');
  let busy = $state(false);
  let error = $state<EngineError | null>(null);

  export function open(message: string): void {
    text = message;
    error = null;
    dialog?.show();
  }

  async function run(): Promise<void> {
    busy = true;
    error = await onconfirm();
    busy = false;
    if (!error) dialog?.close();
  }
</script>

<Dialog bind:this={dialog} size="sm" {title} role="alertdialog">
  <p>{text}</p>
  {#if error}<ProblemRow message={error.message} code={error.code} />{/if}
  {#snippet footer()}
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
    <Button variant="primary" disabled={busy} onclick={run}>{confirmLabel}</Button>
  {/snippet}
</Dialog>
