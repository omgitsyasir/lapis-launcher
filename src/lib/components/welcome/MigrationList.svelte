<script lang="ts">
  import type { MigrationRow, RowState } from '../../store-id-migration';
  import Notice from '../patterns/Notice.svelte';

  let { rows }: { rows: MigrationRow[] } = $props();

  const STATE_TEXT: Record<RowState, string> = {
    waiting: 'Waiting',
    working: 'Moving…',
    done: 'Moved',
    failed: 'Failed',
    blocked: 'Close this game',
  };
</script>

<ul>
  {#each rows as row (row.gameId)}
    <li class={row.state}>
      <div class="head">
        <strong>{row.title}</strong>
        <span class="state" role="status">{STATE_TEXT[row.state]}</span>
      </div>
      <ul class="folders mono">
        {#each row.folders as folder (folder)}<li>{folder}</li>{/each}
      </ul>
      {#if row.warning}<Notice tone="warn">{row.warning}</Notice>{/if}
      {#if row.error}<Notice tone="error">{row.error}</Notice>{/if}
    </li>
  {/each}
</ul>

<style>
  ul {
    display: grid;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    gap: var(--space-1);
  }

  ul > li {
    padding: var(--space-2) var(--space-3);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
  }

  .head {
    display: flex;
    justify-content: space-between;
    gap: var(--space-2);
  }

  .state {
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .done .state {
    color: var(--status-installed);
  }

  .failed .state,
  .blocked .state {
    color: var(--status-error);
  }

  .folders {
    gap: 0;
    font-size: var(--text-sm);
    color: var(--text-muted);
    overflow-wrap: anywhere;
  }

  .folders li {
    padding: 0;
    background: none;
    border: 0;
  }
</style>
