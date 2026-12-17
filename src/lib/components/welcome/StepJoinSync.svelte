<script lang="ts">
  import Check from 'lucide-svelte/icons/check';
  import { onMount } from 'svelte';
  import { userIdentity } from '../../stores/user-identity.svelte';
  import type { InitialDataset } from '../../user-identity-types';
  import Button from '../ui/Button.svelte';
  import WelcomeActions from './WelcomeActions.svelte';

  let { ondone }: { ondone: () => void } = $props();

  const DATASETS: { id: InitialDataset; label: string }[] = [
    { id: 'identity', label: 'Your identity and profile' },
    { id: 'library', label: 'Your library' },
    { id: 'saves', label: 'Your saves' },
    { id: 'friends', label: 'Your friends' },
  ];

  onMount(() => void userIdentity.readInitialSync());

  const finished = $derived(DATASETS.every(({ id }) => userIdentity.arrived.includes(id)));
</script>

<p role="status">{finished ? 'Done. This device is you.' : 'Syncing your library…'}</p>
<ul>
  {#each DATASETS as { id, label } (id)}
    {@const arrived = userIdentity.arrived.includes(id)}
    <li class:arrived>
      <span class="mark" aria-hidden="true">{#if arrived}<Check size="1rem" strokeWidth={2} />{/if}</span>
      <span>{label}</span>
      <span class="sr-only">{arrived ? 'done' : 'waiting'}</span>
    </li>
  {/each}
</ul>
<WelcomeActions>
  <Button variant="primary" disabled={!finished} onclick={ondone}>{finished ? 'Done' : 'Syncing…'}</Button>
</WelcomeActions>

<style>
  p {
    margin: 0;
  }

  ul {
    display: grid;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-muted);
  }

  li.arrived {
    color: var(--text-primary);
  }

  .mark {
    display: grid;
    place-items: center;
    width: 1.25rem;
    height: 1.25rem;
    border: 1px solid var(--border-strong);
    border-radius: 50%;
    color: var(--status-installed);
  }
</style>
