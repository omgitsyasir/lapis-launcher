<script lang="ts">
  import { storage } from '../../stores/storage.svelte';
  import { ui } from '../../stores/ui.svelte';
  import { barSegments, formatSize, wholePercents, STORAGE_ORDER, totalBytes } from '../../storage-logic';
  import type { StorageCategory } from '../../storage-types';
  import RefreshCw from 'lucide-svelte/icons/refresh-cw';
  import Dialog from '../patterns/Dialog.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Notice from '../patterns/Notice.svelte';
  import SettingsSection from '../patterns/SettingsSection.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import StorageBar from './StorageBar.svelte';
  import StorageRow from './StorageRow.svelte';

  type Props = {
    /** Go to another settings page. */
    onnavigate: (id: string) => void;
    /** Close Settings. */
    onclose: () => void;
  };

  let { onnavigate, onclose }: Props = $props();

  type Action =
    | { kind: 'show-installed' }
    | { kind: 'page'; label: string; id: string }
    | { kind: 'clear'; label: string; target: 'media' | 'transfers'; what: string };

  const META: Record<StorageCategory, { title: string; text: string; color: string; action?: Action }> = {
    games: {
      title: 'Games', color: '--tone-blue', text: 'Installed games in all your library folders.',
      action: { kind: 'show-installed' },
    },
    snapshots: {
      title: 'Save snapshots', color: '--tone-green', text: 'Copies of your saves, kept so you can roll back.',
      action: { kind: 'page', label: 'Manage', id: 'saves' },
    },
    transfers: {
      title: 'P2P downloads', color: '--tone-violet', text: 'Parts of games being sent to or from your devices.',
      action: { kind: 'clear', label: 'Clear finished', target: 'transfers', what: 'the files of finished P2P transfers' },
    },
    extensions: {
      title: 'Emulators & extensions', color: '--tone-amber', text: 'Steam emulator builds and installed extensions.',
      action: { kind: 'page', label: 'Manage', id: 'extensions' },
    },
    media: {
      title: 'Images & web cache', color: '--tone-pink', text: 'Cover art and store pages the window has loaded.',
      action: { kind: 'clear', label: 'Clear cache', target: 'media', what: 'the cached images and store pages' },
    },
    library: {
      title: 'Library & settings', color: '--tone-teal', text: 'Your library, playtime and settings. Nothing here can be cleared.',
    },
  };

  const colors = Object.fromEntries(STORAGE_ORDER.map((key) => [key, META[key].color]));

  let pending = $state<Extract<Action, { kind: 'clear' }> | null>(null);
  let dialog = $state<Dialog>();

  $effect(() => {
    void storage.load();
  });

  let usage = $derived(storage.usage);
  let known = $derived(usage !== null);
  let labels = $derived(usage ? wholePercents(usage) : null);
  let measured = $derived(
    usage ? new Date(usage.measuredAt).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' }) : '',
  );

  function run(action: Action): void {
    if (action.kind === 'show-installed') {
      ui.go({ kind: 'library', section: 'installed' });
      onclose();
    } else if (action.kind === 'page') {
      onnavigate(action.id);
    } else {
      pending = action;
      dialog?.show();
    }
  }

  async function clear(): Promise<void> {
    const target = pending?.target;
    dialog?.close();
    if (target) await storage.clear(target);
  }
</script>

<Card>
  {#if usage && labels}
    <div class="total">
      <span class="big mono">{formatSize(totalBytes(usage))}</span>
      <span class="muted">used by Lapis on this device</span>
    </div>
    <StorageBar
      segments={barSegments(usage)}
      {colors}
      label={STORAGE_ORDER.map((key) => `${META[key].title} ${labels[key]}%`).join(', ')}
    />
  {:else if storage.needsCore}
    <div class="total"><span class="big mono">Size unknown</span></div>
    <Notice tone="info" role="note">Sizes need a newer Lapis core.</Notice>
  {:else if storage.error}
    <Notice tone="error" error={storage.error}>Sizes could not be read.</Notice>
  {:else}
    <EmptyState text="Measuring…" />
  {/if}
  <div class="measured">
    {#if known}<span class="hint">Measured at {measured}</span>{/if}
    {#if !storage.needsCore}
      <Button size="sm" icon={RefreshCw} disabled={storage.loading} onclick={() => storage.load(true)}>
        Refresh
      </Button>
    {/if}
  </div>
</Card>

{#if storage.error && known}
  <Notice tone="error" error={storage.error}>That did not work.</Notice>
{/if}

<SettingsSection title="Breakdown">
  {#each STORAGE_ORDER as key (key)}
    {@const meta = META[key]}
    {@const act = meta.action}
    <StorageRow
      title={meta.title}
      description={meta.text}
      color={meta.color}
      size={usage ? formatSize(usage.categories[key].bytes) : storage.needsCore || storage.error ? 'Size unknown' : '…'}
    >
      {#snippet control()}
        {#if act && (act.kind !== 'clear' || known)}
          <Button
            size="sm"
            disabled={act.kind === 'clear' && storage.clearing !== null}
            onclick={() => run(act)}
          >
            {act.kind === 'show-installed' ? 'Show installed' : act.label}
          </Button>
        {/if}
      {/snippet}
    </StorageRow>
  {/each}
</SettingsSection>

<Dialog bind:this={dialog} size="sm" title={pending?.label ?? 'Clear'} role="alertdialog" onclose={() => (pending = null)}>
  <p>This removes {pending?.what ?? ''}. Lapis rebuilds what it needs when it needs it.</p>
  {#snippet footer()}
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
    <Button variant="primary" onclick={clear}>{pending?.label ?? 'Clear'}</Button>
  {/snippet}
</Dialog>

<style>
  .total {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-2) var(--space-3);
    margin-bottom: var(--space-3);
  }

  .big {
    font-size: 1.75rem;
    font-weight: 650;
    color: var(--text-primary);
  }

  .measured {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    margin-top: var(--space-3);
  }
</style>
