<script lang="ts">
  import { discordProblemText } from '../../discord-errors';
  import { effectiveDiscord, overrideCount, resetAll, resetOverride, setOverride } from '../../discord-overrides';
  import type { DiscordForm, DiscordOverrides } from '../../discord-types';
  import type { EngineError } from '../../types';
  import { discord } from '../../stores/discord.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Notice from '../patterns/Notice.svelte';
  import SectionHeader from '../patterns/SectionHeader.svelte';
  import Button from '../ui/Button.svelte';
  import DiscordSections from './DiscordSections.svelte';
  import PreviewPane from './PreviewPane.svelte';

  /**
   * Edit Game's Discord tab: every option shows the default or this game's own value. The
   * overrides are a draft the dialog saves; `null` means they could not be read.
   */
  let { gameId, overrides = $bindable(), error = null }: {
    gameId: string;
    overrides: DiscordOverrides | null;
    error?: EngineError | null;
  } = $props();

  const current = (): DiscordOverrides => overrides ?? {};

  function change(next: DiscordOverrides): void {
    if (overrides !== null) overrides = next;
  }

  const form: DiscordForm = {
    mode: 'game',
    get settings() { return effectiveDiscord(discord.defaults, current()); },
    get defaults() { return discord.defaults; },
    get overrides() { return current(); },
    get tags() { return discord.tags; },
    get collections() { return discord.collections; },
    set: (key, value) => change(setOverride(current(), key, value)),
    reset: (key) => change(resetOverride(current(), key)),
  };

  $effect(() => {
    if (!discord.loaded) void discord.load();
    void discord.pick(gameId);
  });
</script>

<div class="tab">
  <div class="form">
    <SectionHeader
      title="Discord"
      description="Settings here replace the defaults for this game only."
    >
      {#snippet actions()}
        <Button size="sm" disabled={overrideCount(current()) === 0} onclick={() => change(resetAll())}>
          Reset all to default
        </Button>
      {/snippet}
    </SectionHeader>
    {#if discord.problem}
      <Notice tone="warn" boxed>{discordProblemText(discord.problem)}</Notice>
    {/if}
    {#if error}
      <Notice tone="error" {error}>Discord settings could not be read, so they will not be saved.</Notice>
    {/if}
    {#if overrides !== null}
      <DiscordSections {form} />
    {:else if !error}
      <EmptyState status text="Loading…" />
    {/if}
  </div>
  <aside aria-label="Live preview">
    <PreviewPane settings={form.settings} pick={false} />
  </aside>
</div>

<style>
  .tab {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 15rem);
    gap: var(--space-4);
    align-items: start;
  }

  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
    min-width: 0;
  }

  aside {
    position: sticky;
    top: 0;
  }
</style>
