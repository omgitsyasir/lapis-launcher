<script lang="ts">
  import { friendly } from '../../play-errors';
  import type { GameView } from '../../game';
  import { emulator } from '../../stores/emulator.svelte';
  import { ui } from '../../stores/ui.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Notice from '../patterns/Notice.svelte';
  import SectionHeader from '../patterns/SectionHeader.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import EmulatorAppIdChoice from './EmulatorAppIdChoice.svelte';
  import EmulatorConfirm from './EmulatorConfirm.svelte';
  import EmulatorSavesRow from './EmulatorSavesRow.svelte';

  /** Ends the text with one full stop: problems from the engine may already carry one. */
  const sentence = (text: string): string => (/[.!?]$/.test(text) ? text : `${text}.`);

  let { game }: { game: GameView } = $props();

  let status = $derived(emulator.status.get(game.id));
  let error = $derived(emulator.errors.get(game.id));
  let busy = $derived(
    emulator.pending.has(game.id) || game.state === 'Running' || game.state === 'Suspended',
  );
  let usable = $derived(status?.candidates.filter((item) => item.usable) ?? []);
  let unusable = $derived(status?.candidates.filter((item) => !item.usable) ?? []);
  let blocked = $derived(status?.info.overlayBlocked ?? []);

  let chosen = $state('');
  let appId = $state('');
  let confirm = $state<EmulatorConfirm>();

  let candidate = $derived(usable.find((item) => item.id === chosen));
  let validId = $derived(/^(?!0+$)\d{1,10}$/.test(appId.trim()));
  let canBind = $derived(
    !busy && !!candidate && validId && blocked.length === 0 && !!status?.targets,
  );
  // The game already has another id in the pack's namespace; the player picks which one wins.
  let existingId = $derived(
    candidate?.emulates
      ? new RegExp(`^${candidate.emulates}:(\\d+)$`).exec(game.canonicalId)?.[1]
      : undefined,
  );
  let conflict = $derived(error?.code === 'emulator.appIdConflict' && !!candidate && !!existingId);
  let boundName = $derived(
    status?.candidates.find((item) => item.id === status?.binding?.extensionId)?.displayName ??
      status?.binding?.extensionId,
  );

  $effect(() => {
    void emulator.load(game.id);
  });

  // Whatever is stored (or suggested) is what the form starts from.
  $effect(() => {
    if (!status) return;
    chosen = status.binding?.extensionId ?? status.candidates.find((item) => item.usable)?.id ?? '';
    appId = status.binding?.appId ?? status.suggestedAppId ?? '';
  });

  function openExtensions(): void {
    ui.go({ kind: 'extensions' });
  }
</script>

<Card>
  <div class="stack">
    <SectionHeader
      title="Steam emulator"
      description={status
        ? "Replaces the game's Steam library while it runs, so it starts without Steam. Only for games you own."
        : undefined}
    />
    {#if !status}
      {#if !error}<EmptyState status text="Reading…" />{/if}
    {:else}
      {#if blocked.length}
        <Notice tone="error" role="note">{friendly({ code: 'emulator.protected', message: '' })}</Notice>
        <ul class="reasons">
          {#each blocked as reason (reason)}<li>{reason}</li>{/each}
        </ul>
      {:else if status.info.overlayAskFirst}
        <Notice tone="warn">
          This game's protection is known{status.info.protectionNotice ? `: ${status.info.protectionNotice}` : ''}.
          You will be asked to confirm.
        </Notice>
      {/if}
      {#if status.scanError}
        <Notice tone="warn" error={{ message: friendly(status.scanError), code: status.scanError.code }} />
      {/if}
      {#if status.binding}
        <p>
          <Pill tone="accent">Bound</Pill>
          {boundName} · app id <span class="mono">{status.binding.appId ?? 'unknown'}</span>
        </p>
        {#each status.binding.notes as note (note)}
          <Notice tone="warn">{note}</Notice>
        {/each}
        {#if status.binding.files.length > 0}
        <details>
          <summary class="hint">Files written at launch ({status.binding.files.length})</summary>
          <ul class="mono">
            {#each status.binding.files as path (path)}<li>{path}</li>{/each}
          </ul>
        </details>
        {/if}
        <Button disabled={busy} onclick={() => void emulator.clear(game.id)}>Remove emulator</Button>
        <EmulatorSavesRow {game} />
      {:else if usable.length === 0}
        <EmptyState text="No emulator is ready. Install and enable one in Extensions." />
        <div><Button size="sm" variant="ghost" onclick={openExtensions}>Open Extensions</Button></div>
      {:else}
        {#if conflict && candidate?.emulates && existingId}
          <EmulatorAppIdChoice
            namespace={candidate.emulates}
            typed={appId.trim()}
            existing={existingId}
            disabled={busy}
            onrelink={() => void emulator.bind(game.id, candidate.id, appId.trim(), true, true)}
            onkeep={() => {
              appId = existingId;
              void emulator.bind(game.id, candidate.id, existingId, true, false);
            }}
          />
        {/if}
        <div class="form">
          <label>
            Emulator
            <select bind:value={chosen} disabled={busy}>
              {#each usable as item (item.id)}
                <option value={item.id}>{item.displayName} {item.version}</option>
              {/each}
            </select>
          </label>
          <label>
            Steam app id {status.suggestedAppId ? '' : '(required)'}
            <input bind:value={appId} type="text" inputmode="numeric" disabled={busy} />
          </label>
          <Button variant="primary" disabled={!canBind} onclick={() => confirm?.show()}>Bind…</Button>
        </div>
      {/if}
      {#each unusable as item (item.id)}
        <p class="hint">
          <span class="mono">{item.displayName}</span> is not usable:
          {sentence(item.problem ?? (item.enabled ? 'it has a problem' : 'it is turned off'))}
          <Button size="sm" variant="ghost" onclick={openExtensions}>Open Extensions</Button>
        </p>
      {/each}
    {/if}
    {#if error && !conflict}
      <Notice tone="error" error={{ message: friendly(error), code: error.code }} />
    {/if}
  </div>
</Card>
{#if candidate && status?.targets}
  <EmulatorConfirm
    bind:this={confirm}
    title={game.title}
    {candidate}
    {appId}
    targets={status.targets}
    info={status.info}
    onconfirm={() => void emulator.bind(game.id, candidate.id, appId.trim(), true)}
  />
{/if}

<style>
  .form {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--space-3);
  }

  label {
    display: grid;
    gap: var(--space-1);
    font-size: var(--text-sm);
  }

  .stack {
    display: grid;
    justify-items: start;
    gap: var(--space-2);
  }

  .stack > :global(*) {
    max-width: 100%;
  }

  ul {
    padding-left: var(--space-4);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  .reasons {
    color: var(--status-error);
  }
</style>
