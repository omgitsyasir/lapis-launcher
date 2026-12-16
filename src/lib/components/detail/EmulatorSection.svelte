<script lang="ts">
  import { friendly } from '../../play-errors';
  import type { GameView } from '../../game';
  import { emulator } from '../../stores/emulator.svelte';
  import { ui } from '../../stores/ui.svelte';
  import Zap from 'lucide-svelte/icons/zap';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Notice from '../patterns/Notice.svelte';
  import ProblemRow from '../patterns/ProblemRow.svelte';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';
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

  /** An emulator pack that is too old gets "Update"; any other problem is fixed in Extensions. */
  const fixLabel = (problem: string | null): string =>
    problem && /update|too old|outdated/i.test(problem) ? 'Update' : 'Open Extensions';

  function openExtensions(): void {
    ui.go({ kind: 'extensions' });
  }
</script>

<div class="block">
  <SettingsRow
    icon={Zap}
    title="Steam emulator"
    description="Replaces the game's Steam library while it runs, so it starts without Steam. Only for games you own."
  >
    {#snippet control()}
      {#if status?.binding}
        <Pill tone="accent">Bound</Pill>
        <Button size="sm" disabled={busy} onclick={() => void emulator.clear(game.id)}>Remove emulator</Button>
      {/if}
    {/snippet}
  </SettingsRow>
  <div class="body">
      {#if !status}
        {#if !error}<EmptyState status text="Reading…" />{/if}
      {:else}
        {#if blocked.length}
          <ProblemRow
            message={friendly({ code: 'emulator.protected', message: '' })}
            code="emulator.protected"
            detail={blocked.join('; ')}
          />
        {:else if status.info.overlayAskFirst}
          <Notice tone="warn">
            This game's protection is known{status.info.protectionNotice ? `: ${status.info.protectionNotice}` : ''}.
            You will be asked to confirm.
          </Notice>
        {/if}
        {#if status.scanError}
          <ProblemRow
            message={friendly(status.scanError)}
            code={status.scanError.code}
            fixLabel="Try again"
            onfix={() => void emulator.load(game.id)}
          />
        {/if}
        {#if status.binding}
          <p>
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
          <ProblemRow
            message="{item.displayName} cannot be used: {sentence(item.problem ?? (item.enabled ? 'it has a problem' : 'it is turned off'))}"
            fixLabel={fixLabel(item.problem)}
            onfix={openExtensions}
          />
        {/each}
      {/if}
      {#if error && !conflict}
        <ProblemRow message={friendly(error)} code={error.code} detail={error.message} />
      {/if}
  </div>
</div>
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
  .block:not(:first-child) {
    border-top: 1px solid var(--border-subtle);
  }

  .body {
    display: grid;
    justify-items: start;
    gap: var(--space-2);
    padding: 0 var(--space-4) var(--space-4);
  }

  .body > :global(*) {
    max-width: 100%;
  }

  .body > :global(.problem) {
    justify-self: stretch;
  }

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

  ul {
    padding-left: var(--space-4);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }
</style>
