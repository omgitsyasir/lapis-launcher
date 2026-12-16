<script lang="ts">
  import { friendly, hasFriendly } from '../../play-errors';
  import type { Wizard } from '../../stores/wizard.svelte';
  import MatchResults from '../edit/MatchResults.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Button from '../ui/Button.svelte';

  let { wiz }: { wiz: Wizard } = $props();

  let manual = $state('');
</script>

<p class="hint">
  Link the game to a Steam entry so its details can be downloaded. You can skip this and add it as a local game.
</p>
<form onsubmit={(event) => { event.preventDefault(); void wiz.search(); }}>
  <input type="text" aria-label="Search Steam" bind:value={wiz.title} />
  <Button type="submit" disabled={wiz.busy !== null || !wiz.title.trim()}>Search</Button>
</form>
{#if wiz.busy === 'searching'}
  <EmptyState status text="Searching…" />
{/if}
{#if wiz.searchProblem}
  <p class="hint">Search is unavailable: {wiz.searchProblem}</p>
{/if}
{#if wiz.results}
  <MatchResults
    results={wiz.results} searched={wiz.searched} blockOf={wiz.blockOf}
    selected={wiz.canonicalId} onpick={(candidate) => wiz.pick(wiz.canonicalId === candidate.canonicalId ? null : candidate)}
  />
{/if}
<label>
  Store id (optional)
  <input
    type="text" class="mono" placeholder="steam:1740300" value={manual}
    oninput={(event) => { manual = event.currentTarget.value; wiz.setId(manual); }}
  />
  {#if wiz.idProblem}<span class="hint">{wiz.idProblem}</span>{/if}
</label>
{#if wiz.canonicalId}
  <p>Linking to <span class="mono">{wiz.canonicalId}</span></p>
{:else}
  <EmptyState text="No link: the game is added as a local game." />
{/if}

<style>
  form {
    display: flex;
    gap: var(--space-2);
  }

  form input {
    flex: 1;
  }

  label {
    display: grid;
    gap: var(--space-2);
  }
</style>
