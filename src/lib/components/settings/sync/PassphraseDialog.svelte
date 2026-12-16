<script lang="ts">
  import { sync } from '../../../stores/sync.svelte';
  import type { RemoteDto } from '../../../sync-types';
  import type { EngineError } from '../../../types';
  import Dialog from '../../patterns/Dialog.svelte';
  import Notice from '../../patterns/Notice.svelte';
  import ProblemRow from '../../patterns/ProblemRow.svelte';
  import Button from '../../ui/Button.svelte';

  let dialog = $state<Dialog>();
  let remote = $state<RemoteDto | null>(null);
  let creating = $state(false);
  let passphrase = $state('');
  let again = $state('');
  let error = $state<EngineError | null>(null);

  const mismatch = $derived(creating && again !== '' && again !== passphrase);
  const ready = $derived(passphrase !== '' && (!creating || again === passphrase));

  /** `create`: the first passphrase (typed twice); otherwise the one already set. */
  export function open(target: RemoteDto, create: boolean): void {
    remote = target;
    creating = create;
    passphrase = again = '';
    error = null;
    dialog?.show();
  }

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!remote || !ready) return;
    error = await sync.unlock(remote, passphrase);
    if (!error) dialog?.close();
  }
</script>

<Dialog
  bind:this={dialog}
  size="sm"
  title={creating ? 'Set a passphrase' : 'Unlock'}
  lede={remote ? `For ${remote.name}.` : undefined}
  onclose={() => (passphrase = again = '')}
>
  <form id="passphrase" onsubmit={save}>
    <label>
      <span>Passphrase</span>
      <input type="password" bind:value={passphrase} autocomplete="off" required />
    </label>
    {#if creating}
      <label>
        <span>Type it again</span>
        <input type="password" bind:value={again} autocomplete="off" required aria-invalid={mismatch ? true : undefined} />
      </label>
      {#if mismatch}<Notice tone="error">The two passphrases are not the same.</Notice>{/if}
      <Notice tone="warn" boxed>If you forget it, nobody can recover these saves.</Notice>
    {/if}
    {#if error}<ProblemRow message={error.message} code={error.code} />{/if}
  </form>
  {#snippet footer()}
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
    <Button
      variant="primary"
      type="submit"
      form="passphrase"
      disabled={!ready || (remote ? sync.isPending(`unlock:${remote.remoteId}`) : false)}
    >
      {creating ? 'Set passphrase' : 'Unlock'}
    </Button>
  {/snippet}
</Dialog>

<style>
  form {
    display: grid;
    gap: var(--space-3);
  }

  label {
    display: grid;
    gap: var(--space-1);
    font-size: var(--text-sm);
  }

  label span {
    color: var(--text-secondary);
  }
</style>
