<script lang="ts">
  import { DATASETS } from '../../../sync-logic';
  import { sync } from '../../../stores/sync.svelte';
  import type { Dataset, RemoteDto } from '../../../sync-types';
  import type { EngineError } from '../../../types';
  import Dialog from '../../patterns/Dialog.svelte';
  import ProblemRow from '../../patterns/ProblemRow.svelte';
  import Button from '../../ui/Button.svelte';

  let dialog = $state<Dialog>();
  let remote = $state<RemoteDto | null>(null);
  let chosen = $state<Dataset[]>([]);
  let error = $state<EngineError | null>(null);

  /** What the extension can carry; everything when its manifest does not say. */
  const carried = $derived(
    remote ? (sync.schemas[remote.extensionId]?.datasets ?? DATASETS.map((item) => item.id)) : [],
  );

  export function open(target: RemoteDto): void {
    remote = target;
    chosen = [...target.datasets];
    error = null;
    void sync.schemaOf(target.extensionId);
    dialog?.show();
  }

  function toggle(id: Dataset, on: boolean): void {
    chosen = on ? [...chosen, id] : chosen.filter((item) => item !== id);
  }

  async function save(): Promise<void> {
    if (!remote || chosen.length === 0) return;
    error = await sync.setDatasets(remote.remoteId, chosen);
    if (!error) dialog?.close();
  }
</script>

<Dialog
  bind:this={dialog}
  size="sm"
  title="Choose what syncs"
  lede={remote ? `What ${remote.name} keeps in step.` : undefined}
>
  <ul>
    {#each DATASETS as item (item.id)}
      <li>
        <label>
          <input
            type="checkbox"
            checked={chosen.includes(item.id)}
            disabled={!carried.includes(item.id)}
            onchange={(event) => toggle(item.id, event.currentTarget.checked)}
          />
          {item.label}
        </label>
      </li>
    {/each}
  </ul>
  {#if chosen.length === 0}<p class="hint">Pick at least one.</p>{/if}
  {#if error}<ProblemRow message={error.message} code={error.code} />{/if}
  {#snippet footer()}
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
    <Button
      variant="primary"
      disabled={chosen.length === 0 || (remote ? sync.isPending(`datasets:${remote.remoteId}`) : false)}
      onclick={save}
    >
      Save
    </Button>
  {/snippet}
</Dialog>

<style>
  ul {
    display: grid;
    gap: var(--space-2);
  }

  label {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
</style>
