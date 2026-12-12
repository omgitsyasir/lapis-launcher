<script lang="ts">
  import RefreshCw from 'lucide-svelte/icons/refresh-cw';
  import { extensions } from '../../stores/extensions.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import PublisherTrust from './PublisherTrust.svelte';

  /** The extension whose approval is waiting for a second click. */
  let confirming = $state<string | null>(null);

  // Errors of packages that never became an extension have no row of their own.
  let loose = $derived.by(() => {
    const listed = new Set(extensions.overview.extensions.map((item) => item.id.toLowerCase()));
    return extensions.overview.errors.filter(
      (error) => !listed.has(error.extensionId?.toLowerCase() ?? ''),
    );
  });
</script>

<div class="head">
  <h1>Extensions</h1>
  <Button icon={RefreshCw} disabled={extensions.busy} onclick={() => void extensions.rescan()}>
    Rescan
  </Button>
</div>
{#if extensions.error}
  <p role="alert">{extensions.error.message} <span class="mono muted">{extensions.error.code}</span></p>
{/if}
<div class="stack">
  <ul>
    {#each extensions.overview.extensions as extension (extension.id)}
      {@const problems = extensions.problemsOf(extension)}
      {@const blocked = extensions.isBlocked(extension)}
      <Card as="li">
        <div class="title">
          <h2>{extension.displayName}</h2>
          <Toggle
            checked={extension.enabled}
            label="Enable {extension.displayName}"
            onchange={(enabled) => void extensions.setEnabled(extension.id, enabled)}
          />
        </div>
        <p class="mono muted">{extension.id} {extension.version}</p>
        <p>
          {#if extension.enabled && blocked}
            <Pill tone="warn">Enabled, not usable</Pill>
          {:else}
            <Pill tone={extension.enabled ? 'installed' : 'neutral'}>
              {extension.enabled ? 'Enabled' : 'Disabled'}
            </Pill>
          {/if}
          <Pill>{extension.kind}</Pill>
        </p>
        {#each problems as problem}
          <p class="muted">{problem}</p>
        {/each}
        {#if extension.isExecutable}
          {#if confirming === extension.id && blocked}
            <p>This program will run with your own user rights. It is not sandboxed.</p>
            <div class="buttons">
              <Button
                size="sm"
                variant="primary"
                disabled={extensions.busy}
                onclick={() => {
                  confirming = null;
                  void extensions.approve(extension.id, extension.version);
                }}
              >
                Confirm approval
              </Button>
              <Button size="sm" onclick={() => (confirming = null)}>Cancel</Button>
            </div>
          {:else}
            <div class="buttons">
              {#if blocked}
                <Button size="sm" disabled={extensions.busy} onclick={() => (confirming = extension.id)}>
                  Approve
                </Button>
              {/if}
              {#if extensions.mayBeApproved(extension)}
                <Button
                  size="sm"
                  disabled={extensions.busy}
                  onclick={() => void extensions.revoke(extension.id, extension.version)}
                >
                  Revoke approval
                </Button>
              {/if}
            </div>
          {/if}
        {/if}
      </Card>
    {:else}
      <li class="muted">No extensions installed.</li>
    {/each}
  </ul>
  {#if loose.length}
    <Card>
      <h2>Could not load</h2>
      {#each loose as error (error.folder)}
        <p class="mono muted">{error.folder}</p>
        <p>{error.message}</p>
      {/each}
    </Card>
  {/if}
  <PublisherTrust />
</div>

<style>
  .head,
  .title {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
  }

  .head {
    margin-bottom: 1rem;
  }

  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(16rem, 100%), 1fr));
    gap: 0.75rem;
  }

  .stack {
    display: grid;
    gap: 0.75rem;
  }

  h2 {
    font-size: 0.9375rem;
    overflow-wrap: anywhere;
  }

  p {
    margin: 0.375rem 0;
    overflow-wrap: anywhere;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 0.375rem;
  }
</style>
