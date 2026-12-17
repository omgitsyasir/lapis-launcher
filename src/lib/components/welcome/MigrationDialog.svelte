<script lang="ts">
  import { onMount } from 'svelte';
  import { storeIdMigration as migration } from '../../stores/store-id-migration.svelte';
  import Dialog from '../patterns/Dialog.svelte';
  import Notice from '../patterns/Notice.svelte';
  import ProgressBar from '../patterns/ProgressBar.svelte';
  import Button from '../ui/Button.svelte';
  import MigrationList from './MigrationList.svelte';

  let dialog = $state<Dialog>();

  const label = $derived(
    migration.blocked.length > 0 ? 'Try again' : migration.failed.length > 0 ? 'Retry' : 'Move my saves',
  );

  const lede = $derived(
    migration.reason === 'change'
      ? 'You changed your Steam ID. Saves are renamed to match, and a snapshot is taken first.'
      : 'Your account uses a different Steam ID than this device did. Saves are renamed to match, and a snapshot is taken first.',
  );

  onMount(() => dialog?.show());
</script>

<Dialog
  bind:this={dialog}
  size="lg"
  title="Move your saves to your new Steam ID"
  {lede}
  oncancel={(event) => migration.running && event.preventDefault()}
  onclose={() => migration.postpone()}
>
  <MigrationList rows={migration.rows} />
  {#if migration.running || migration.share > 0}
    <ProgressBar value={migration.share} label="Moving saves" />
  {/if}
  {#if migration.problem}<Notice tone={migration.blocked.length > 0 ? 'warn' : 'error'} boxed>{migration.problem}</Notice>{/if}
  {#snippet footer()}
    <Button variant="ghost" disabled={migration.running} onclick={() => dialog?.close()}>Later</Button>
    <Button variant="primary" disabled={migration.running} onclick={() => void migration.start()}>
      {migration.running ? 'Moving…' : label}
    </Button>
  {/snippet}
</Dialog>
