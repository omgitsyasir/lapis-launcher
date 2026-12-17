<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { api, toEngineError } from '../../api';
  import {
    dirtyParts, draftFrom, keepMedia, tabForError, type EditDraft, type EditTab, type Part,
  } from '../../edit-logic';
  import { listProblems } from '../../media-edit';
  import { discord } from '../../stores/discord.svelte';
  import { gameEdit, PART_LABELS, type PartResult } from '../../stores/game-edit.svelte';
  import type { EngineError, GameEntity } from '../../types';
  import Button from '../ui/Button.svelte';
  import AchievementSourcesTab from './AchievementSourcesTab.svelte';
  import AdvancedTab from './AdvancedTab.svelte';
  import ConfigPathsTab from './ConfigPathsTab.svelte';
  import DiscordGameTab from '../discord/DiscordGameTab.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Notice from '../patterns/Notice.svelte';
  import EditFooter from './EditFooter.svelte';
  import EditMediaTab from './EditMediaTab.svelte';
  import EditTabs from './EditTabs.svelte';
  import GeneralTab from './GeneralTab.svelte';
  import InstallTab from './InstallTab.svelte';
  import LinksTab from './LinksTab.svelte';
  import ScriptsTab from './ScriptsTab.svelte';
  import UnsavedConfirm from './UnsavedConfirm.svelte';

  let { id }: { id: string } = $props();

  let dialog = $state<HTMLDialogElement>();
  let game = $state<GameEntity | null>(null);
  let draft = $state<EditDraft | null>(null);
  let original = $state<EditDraft | null>(null);
  let label = $state('game');
  let tab = $state<EditTab>('general');
  let saving = $state(false);
  let failed = $state<PartResult[]>([]);
  let loadError = $state<EngineError | null>(null);
  let confirming = $state(false);
  let achievements = $state(false);
  let configs = $state(false);
  let discordError = $state<EngineError | null>(null);
  let opener: HTMLElement | null = null;

  let dirty = $derived(draft && original ? dirtyParts($state.snapshot(draft), $state.snapshot(original)).length > 0 : false);

  let listIssue = $derived.by(() => {
    const found = draft ? listProblems(draft.lists) : null;
    if (!found) return null;
    const what = found.list === 'screenshots' ? 'Screenshot' : 'Trailer';
    return `${what} ${found.index + 1}: ${found.message}`;
  });

  onMount(() => {
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    dialog?.showModal();
    void load();
  });
  onDestroy(() => opener?.focus());

  async function load(): Promise<void> {
    try {
      const found = await api.getGame(id);
      if (!found) throw { code: 'game.notFound', message: 'No such game.' };
      game = found;
      const features = await api.engineFeatures().catch(() => null);
      achievements = features?.achievementSources ?? false;
      configs = features?.configPaths ?? false;
      label = found.title;
      original = draftFrom(found);
      draft = draftFrom(found);
    } catch (caught) {
      loadError = toEngineError(caught);
    }
  }

  // The Discord overrides load once the feature is available, even when the extension
  // list arrives after the dialog opened.
  let discordTried = false;
  $effect(() => {
    if (discord.available && draft && original && !discordTried) void loadDiscord();
  });

  async function loadDiscord(): Promise<void> {
    discordTried = true;
    const stored = await discord.forEdit(id);
    discordError = stored.error;
    if (stored.overrides && draft && original) {
      original.discord = $state.snapshot(stored.overrides);
      draft.discord = $state.snapshot(stored.overrides);
    }
  }

  function requestClose(): void {
    if (dirty) confirming = true;
    else gameEdit.close();
  }

  const tabOf = (result: PartResult): EditTab =>
    result.part === 'actions' || result.part === 'saveRules'
      ? 'install'
      : result.part === 'scripts'
        ? 'scripts'
        : result.part === 'achievementSources'
          ? 'achievements'
          : result.part === 'configPaths'
            ? 'configs'
            : result.part === 'discord'
              ? 'discord'
              : tabForError(result.error?.message ?? '');

  /** Parts that saved become the new baseline, shown as the engine now holds them. */
  function rebase(fresh: EditDraft, parts: Part[]): void {
    if (!draft || !original) return;
    for (const part of parts) {
      if (part === 'title') original.title = draft.title = fresh.title;
      if (part === 'details') {
        original.details = structuredClone(fresh.details);
        draft.details = structuredClone(fresh.details);
        draft.media = keepMedia();
        original.lists = structuredClone(fresh.lists);
        draft.lists = structuredClone(fresh.lists);
      }
      if (part === 'actions') {
        original.actions = structuredClone(fresh.actions);
        draft.actions = structuredClone(fresh.actions);
      }
      if (part === 'saveRules') {
        original.savePaths = structuredClone(fresh.savePaths);
        draft.savePaths = structuredClone(fresh.savePaths);
      }
      if (part === 'achievementSources') {
        original.achievementSources = structuredClone(fresh.achievementSources);
        draft.achievementSources = structuredClone(fresh.achievementSources);
      }
      if (part === 'configPaths') {
        original.configPaths = structuredClone(fresh.configPaths);
        draft.configPaths = structuredClone(fresh.configPaths);
      }
      if (part === 'discord') original.discord = structuredClone($state.snapshot(draft.discord));
      if (part === 'scripts') {
        original.scripts = structuredClone(fresh.scripts);
        draft.scripts = structuredClone(fresh.scripts);
      }
    }
  }

  async function save(): Promise<void> {
    if (!draft || !original) return;
    saving = true;
    failed = [];
    const results = await gameEdit.save(id, $state.snapshot(draft), $state.snapshot(original));
    failed = results.filter((result) => !result.ok);
    if (failed.length === 0) {
      saving = false;
      gameEdit.close();
      return;
    }
    await reread(results.filter((result) => result.ok).map((result) => result.part));
    saving = false;
    const first = failed[0];
    if (first) tab = tabOf(first);
  }

  async function reread(saved: Part[] = []): Promise<void> {
    const fresh = await api.getGame(id);
    if (!fresh) return;
    game = fresh;
    rebase(draftFrom(fresh), saved);
  }
</script>

<dialog
  bind:this={dialog}
  aria-label="Edit {label}"
  onclose={() => gameEdit.close()}
  oncancel={(event) => {
    event.preventDefault();
    requestClose();
  }}
>
  <div class="frame">
    <EditTabs selected={tab} onselect={(next) => (tab = next)} {achievements} {configs} discord={discord.available} />
    <div class="panel" id="edit-panel" role="tabpanel" aria-labelledby="edit-tab-{tab}">
      {#if draft && game}
        {#if tab === 'general'}
          <GeneralTab bind:draft {game} />
        {:else if tab === 'advanced'}
          <AdvancedTab bind:draft {game} />
        {:else if tab === 'media'}
          <EditMediaTab bind:draft {game} />
        {:else if tab === 'links'}
          <LinksTab bind:draft />
        {:else if tab === 'scripts'}
          <ScriptsTab bind:draft {game} />
        {:else if tab === 'achievements'}
          <AchievementSourcesTab gameId={game.id} bind:sources={draft.achievementSources} />
        {:else if tab === 'configs'}
          <ConfigPathsTab
            gameId={game.id}
            running={game.state === 'Running' || game.state === 'Suspended'}
            bind:rules={draft.configPaths}
          />
        {:else if tab === 'discord'}
          <DiscordGameTab gameId={game.id} bind:overrides={draft.discord} error={discordError} />
        {:else if tab === 'install'}
          <InstallTab bind:draft {game} onapplied={() => void reread(['actions', 'saveRules'])} />
        {/if}
      {:else if loadError}
        <Notice tone="error" error={loadError} />
      {:else}
        <EmptyState status text="Loading…" />
      {/if}
    </div>
    {#if failed.length}
      <ul class="failed" role="alert">
        {#each failed as result (result.part)}
          <li>
            <strong>{PART_LABELS[result.part]} not saved.</strong>
            {result.error?.message}
            <span class="mono muted">{result.error?.code}</span>
            <Button size="sm" variant="ghost" onclick={() => (tab = tabOf(result))}>Show</Button>
          </li>
        {/each}
      </ul>
    {/if}
    {#if game}
      <EditFooter
        gameId={game.id}
        canonicalId={game.canonicalId}
        title={game.title}
        {dirty}
        {saving}
        problem={listIssue}
        rules={draft ?? {}}
        onsave={() => void save()}
        oncancel={requestClose}
        ondownloaded={() => void reread()}
      />
    {/if}
  </div>
  {#if confirming}
    <UnsavedConfirm onkeep={() => (confirming = false)} ondiscard={() => gameEdit.close()} />
  {/if}
</dialog>

<style>
  dialog {
    width: min(64rem, 100vw - 2rem);
    height: min(44rem, 100vh - 2rem);
    margin: auto;
    padding: 0;
    overflow: hidden;
    background: var(--bg-elevated);
    color: var(--text-primary);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    box-shadow: 0 1.5rem 4rem var(--shadow-color);
  }

  dialog::backdrop {
    background: var(--scrim);
  }

  .frame {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    height: 100%;
    padding: var(--space-4) var(--space-5);
  }

  .panel {
    flex: 1;
    min-height: 0;
    padding: var(--space-1) var(--space-1) var(--space-1) 0;
    overflow-y: auto;
  }

  .failed {
    display: grid;
    gap: var(--space-1);
    color: var(--status-error);
    overflow-wrap: anywhere;
  }
</style>
