<script lang="ts">
  import { extensions } from '../../stores/extensions.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';

  import { api } from '../../api';

  let fingerprints = $state<Record<string, string | null>>({});
  let name = $state('');
  let key = $state('');

  $effect(() => {
    for (const { key } of extensions.overview.publishers) {
      if (key in fingerprints) continue;
      fingerprints[key] = null;
      api.publisherFingerprint(key).then(
        (print) => (fingerprints[key] = print),
        () => undefined,
      );
    }
  });

  async function add(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (await extensions.trust(key.trim(), name.trim())) {
      name = '';
      key = '';
    }
  }
</script>

<Card>
  <h2>Trusted publishers</h2>
  <p class="muted">Programs load only when a publisher you trust signed them.</p>
  <ul>
    {#each extensions.overview.publishers as publisher (publisher.key)}
      <li>
        <div class="text">
          <p>{publisher.name}</p>
          {#if fingerprints[publisher.key]}
            <p class="mono">{fingerprints[publisher.key]}</p>
          {/if}
          <p class="mono muted">{publisher.key}</p>
        </div>
        <Button size="sm" disabled={extensions.busy} onclick={() => void extensions.untrust(publisher.key)}>
          Remove
        </Button>
      </li>
    {:else}
      <li class="muted">No publishers yet.</li>
    {/each}
  </ul>
  <form onsubmit={add}>
    <input bind:value={name} placeholder="Name" aria-label="Publisher name" required />
    <input bind:value={key} class="mono key" placeholder="Public key (base64)" aria-label="Publisher public key" required />
    <Button type="submit" disabled={extensions.busy || !name.trim() || !key.trim()}>Trust</Button>
  </form>
</Card>

<style>
  ul {
    margin: 0.625rem 0;
  }

  li {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.375rem 0;
  }

  .text {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  form {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  input {
    min-width: 0;
    flex: 1 1 8rem;
  }

  .key {
    flex-basis: 14rem;
  }
</style>
