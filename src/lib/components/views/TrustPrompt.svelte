<script lang="ts">
  import { extensionInstalls } from '../../stores/extension-installs.svelte';
  import { extensions } from '../../stores/extensions.svelte';
  import Button from '../ui/Button.svelte';

  let dialog = $state<HTMLDialogElement>();
  let name = $state('');
  let opener: HTMLElement | null = null;

  let prompt = $derived(extensionInstalls.trustPrompt);

  $effect(() => {
    if (!dialog) return;
    if (prompt && !dialog.open) {
      opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
      name = prompt.suggestedName;
      dialog.showModal();
    } else if (!prompt && dialog.open) {
      dialog.close();
    }
  });

  async function trust(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const key = prompt?.extension.publisherKey;
    if (key && (await extensions.trust(key, name.trim()))) dialog?.close();
  }
</script>

<dialog bind:this={dialog} aria-label="Trust this publisher?" onclose={() => { extensionInstalls.closeTrust(); opener?.focus(); }}>
  {#if prompt}
    {@const item = prompt.extension}
    <form onsubmit={trust}>
      <h2>Trust this publisher?</h2>
      <p class="muted">
        Compare the fingerprint with the one the publisher gives you. Trusting only lets this
        publisher's builds be approved. It does not approve or enable anything.
      </p>
      <label>
        Publisher name
        <input bind:value={name} required placeholder="Who made this?" />
      </label>
      <div>
        <small class="muted">Fingerprint</small>
        <p class="print mono">{prompt.fingerprint ?? 'unavailable'}</p>
        <small class="muted">Public key</small>
        <p class="key mono">{item.publisherKey}</p>
      </div>
      <dl>
        <dt>Extension</dt>
        <dd>{item.displayName} <span class="mono muted">{item.id} {item.version}</span></dd>
        <dt>Kind</dt>
        <dd>{item.kind}</dd>
        <dt>Provides</dt>
        <dd class="mono">{item.provides.length ? item.provides.join(', ') : 'none'}</dd>
        <dt>Permissions</dt>
        <dd>{item.permissions.length ? item.permissions.join(', ') : 'none'}</dd>
      </dl>
      {#if item.isExecutable}
        <p class="warn">This is a program. It runs with your own user rights and is not sandboxed.</p>
      {/if}
      {#if extensions.error}
        <p class="warn" role="alert">{extensions.error.message} ({extensions.error.code})</p>
      {/if}
      <div class="actions">
        <Button variant="ghost" onclick={() => dialog?.close()}>Not now</Button>
        <Button variant="primary" type="submit" disabled={extensions.busy || !name.trim()}>
          Trust publisher
        </Button>
      </div>
    </form>
  {/if}
</dialog>

<style>
  dialog {
    width: min(34rem, 100vw - 2rem);
    margin: auto;
    padding: 1.25rem;
    background: var(--bg-elevated);
    color: var(--text-primary);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    box-shadow: 0 1.5rem 4rem var(--shadow-color);
  }

  dialog::backdrop {
    background: var(--scrim);
  }

  form,
  label {
    display: grid;
    gap: 0.375rem;
  }

  form {
    gap: 0.875rem;
  }

  p {
    margin: 0.25rem 0;
    overflow-wrap: anywhere;
  }

  .print {
    font-size: 1.125rem;
    font-weight: 600;
    letter-spacing: 0.04em;
  }

  .key {
    font-size: 0.75rem;
  }

  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: 0.25rem 0.75rem;
  }

  dt {
    color: var(--text-muted);
  }

  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .warn {
    color: var(--status-warn);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 0.5rem;
  }
</style>
