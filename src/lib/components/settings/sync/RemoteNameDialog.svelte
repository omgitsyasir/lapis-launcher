<script lang="ts">
  import { sync } from '../../../stores/sync.svelte';
  import type { RemoteDto } from '../../../sync-types';
  import type { EngineError } from '../../../types';
  import Dialog from '../../patterns/Dialog.svelte';
  import ProblemRow from '../../patterns/ProblemRow.svelte';
  import Button from '../../ui/Button.svelte';

  let dialog = $state<Dialog>();
  let remote = $state<RemoteDto | null>(null);
  let name = $state('');
  let error = $state<EngineError | null>(null);

  export function open(target: RemoteDto): void {
    remote = target;
    name = target.name;
    error = null;
    dialog?.show();
  }

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!remote || !name.trim()) return;
    error = await sync.renameRemote(remote.remoteId, name);
    if (!error) dialog?.close();
  }
</script>

<Dialog bind:this={dialog} size="sm" title="Rename">
  <form id="rename-remote" onsubmit={save}>
    <input bind:value={name} maxlength="64" required aria-label="Name" />
    {#if error}<ProblemRow message={error.message} code={error.code} />{/if}
  </form>
  {#snippet footer()}
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
    <Button
      variant="primary"
      type="submit"
      form="rename-remote"
      disabled={!name.trim() || (remote ? sync.isPending(`rename:${remote.remoteId}`) : false)}
    >
      Save
    </Button>
  {/snippet}
</Dialog>

<style>
  form {
    display: grid;
    gap: var(--space-3);
  }
</style>
