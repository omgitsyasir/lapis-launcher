<script lang="ts">
  import Plus from 'lucide-svelte/icons/plus';
  import { sync } from '../../../stores/sync.svelte';
  import { remoteAction, type RemoteActionKind } from '../../../sync-logic';
  import type { RemoteDto } from '../../../sync-types';
  import EmptyState from '../../patterns/EmptyState.svelte';
  import ProblemRow from '../../patterns/ProblemRow.svelte';
  import SettingsSection from '../../patterns/SettingsSection.svelte';
  import Button from '../../ui/Button.svelte';
  import AddRemoteDialog from './AddRemoteDialog.svelte';
  import ConfirmDialog from './ConfirmDialog.svelte';
  import DatasetsDialog from './DatasetsDialog.svelte';
  import PassphraseDialog from './PassphraseDialog.svelte';
  import RemoteNameDialog from './RemoteNameDialog.svelte';
  import RemoteRow from './RemoteRow.svelte';

  let { now }: { now: number } = $props();

  let adding = $state<AddRemoteDialog>();
  let renaming = $state<RemoteNameDialog>();
  let datasets = $state<DatasetsDialog>();
  let passphrase = $state<PassphraseDialog>();
  let removal = $state<ConfirmDialog>();
  let removing = $state<RemoteDto | null>(null);

  function act(remote: RemoteDto, kind: RemoteActionKind): void {
    if (kind === 'authorize') void sync.signIn(remote);
    else if (kind === 'unlock') passphrase?.open(remote, false);
    else if (kind === 'create') passphrase?.open(remote, true);
    else void adding?.openEdit(remote);
  }

  /** A new remote carries on with whatever it needs first. */
  function added(remote: RemoteDto): void {
    const next = remoteAction(remote);
    if (next) act(remote, next.kind);
  }

  function menu(remote: RemoteDto, id: string): void {
    if (id === 'rename') renaming?.open(remote);
    else if (id === 'datasets') datasets?.open(remote);
    else if (id === 'test') void sync.test(remote);
    else if (id === 'lock') void sync.lock(remote);
    else {
      removing = remote;
      removal?.open(`Lapis stops syncing with ${remote.name}. Nothing is deleted from it.`);
    }
  }

  const remove = async () => (removing ? sync.removeRemote(removing.remoteId) : null);
</script>

<SettingsSection title="Cloud and folders" description="Where your devices leave changes for each other.">
  {#each sync.cloudRemotes as remote (remote.remoteId)}
    <RemoteRow
      {remote}
      {now}
      syncing={sync.syncing[remote.remoteId] === true}
      waiting={sync.signingIn[remote.remoteId] === true}
      busy={sync.isPending(`signin:${remote.remoteId}`)}
      error={sync.errors[`remote:${remote.remoteId}`] ?? null}
      onaction={(kind) => act(remote, kind)}
      oncancelsignin={() => sync.cancelSignIn(remote.remoteId)}
      onmenu={(id) => menu(remote, id)}
    />
  {:else}
    <div class="pad">
      <EmptyState text="No cloud or folder yet." hint="Add one to sync your saves between devices." />
    </div>
  {/each}
  <div class="pad add">
    <Button icon={Plus} onclick={() => void adding?.openNew()}>Add cloud or folder</Button>
  </div>
</SettingsSection>
{#if sync.errors.remotes}
  <ProblemRow message={sync.errors.remotes.message} code={sync.errors.remotes.code} />
{/if}
<p class="hint">
  Changes from your other devices arrive with the regular sync, every 15 minutes, or when you press Sync now.
</p>

<AddRemoteDialog bind:this={adding} onadded={added} />
<RemoteNameDialog bind:this={renaming} />
<DatasetsDialog bind:this={datasets} />
<PassphraseDialog bind:this={passphrase} />
<ConfirmDialog bind:this={removal} title="Remove" confirmLabel="Remove" onconfirm={remove} />

<style>
  .pad {
    padding: 0.875rem var(--space-4);
  }

  .add {
    border-top: 1px solid var(--border-subtle);
  }

  .hint {
    margin: 0 0 var(--space-5);
  }
</style>
