<script lang="ts">
  import { formatDate } from '../../format';
  import type { GameView } from '../../game';
  import { sourceLabel } from '../../version-logic';
  import { versions } from '../../stores/versions.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import VersionEditForm from './VersionEditForm.svelte';

  let { game }: { game: GameView } = $props();

  let editing = $state(false);
  let confirming = $state(false);

  let version = $derived(game.version);
  let busy = $derived(versions.busy.get(game.id) === true);
  let recorded = $derived(version !== null && version.buildId !== null);

  async function save(input: Parameters<typeof versions.setInstalled>[1]): Promise<void> {
    if (await versions.setInstalled(game.id, input)) editing = false;
  }

  async function clear(): Promise<void> {
    confirming = false;
    await versions.setInstalled(game.id, null);
  }
</script>

<Card>
  <h2>Installed version</h2>
  {#if editing}
    <VersionEditForm {version} {busy} onsave={(input) => void save(input)} oncancel={() => (editing = false)} />
  {:else if recorded && version}
    <dl>
      <dt class="muted">Build id</dt>
      <dd class="mono">{version.buildId}</dd>
      {#if version.label}
        <dt class="muted">Label</dt>
        <dd class="mono">{version.label}</dd>
      {/if}
      {#if version.branch}
        <dt class="muted">Branch</dt>
        <dd class="mono">{version.branch}</dd>
      {/if}
      <dt class="muted">Depots</dt>
      <dd>
        {#each version.depots as depot (depot.depotId)}
          <p class="mono">{depot.depotId}{depot.manifestId ? ` · ${depot.manifestId}` : ''}</p>
        {:else}
          <span class="muted">None recorded</span>
        {/each}
      </dd>
      <dt class="muted">Source</dt>
      <dd>{sourceLabel(version.source)}</dd>
      {#if version.updatedAt}
        <dt class="muted">Updated</dt>
        <dd class="mono">{formatDate(version.updatedAt)}</dd>
      {/if}
    </dl>
    <div class="buttons">
      <Button size="sm" data-focus-key="version-edit" disabled={busy} onclick={() => (editing = true)}>Edit</Button>
      {#if confirming}
        <span role="alert">Clear the installed version?</span>
        <Button size="sm" variant="primary" disabled={busy} onclick={() => void clear()}>Clear</Button>
        <Button size="sm" variant="ghost" onclick={() => (confirming = false)}>Keep</Button>
      {:else}
        <Button size="sm" variant="ghost" disabled={busy} onclick={() => (confirming = true)}>Clear</Button>
      {/if}
    </div>
  {:else}
    <p class="muted">Not recorded</p>
    <p><Button size="sm" data-focus-key="version-edit" onclick={() => (editing = true)}>Set build id</Button></p>
  {/if}
</Card>

<style>
  h2 {
    margin-bottom: 0.5rem;
  }

  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 0.375rem 1rem;
    font-variant-numeric: tabular-nums;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
    margin-top: 0.75rem;
  }
</style>
