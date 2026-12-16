<script lang="ts">
  import Plus from 'lucide-svelte/icons/plus';
  import { onMount } from 'svelte';
  import { api, toEngineError } from '../../api';
  import { blankSource, MAX_SOURCES } from '../../achievement-source-logic';
  import type { AchievementFormat, AchievementSource } from '../../achievement-types';
  import type { EngineError } from '../../types';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import AchievementSourceRow from './AchievementSourceRow.svelte';

  type Props = { gameId: string; sources: AchievementSource[] };

  // The list is the caller's draft; the caller saves it.
  let { gameId, sources = $bindable() }: Props = $props();

  let formats = $state<AchievementFormat[]>([]);
  let error = $state<EngineError | null>(null);

  onMount(() => {
    api.achievementFormats().then(
      (found) => (formats = found),
      (caught) => (error = toEngineError(caught)),
    );
  });
</script>

<Card>
  <div class="head">
    <h2>Achievement sources</h2>
    <Button
      size="sm"
      icon={Plus}
      disabled={sources.length >= MAX_SOURCES || formats.length === 0}
      onclick={() => sources.push(blankSource(formats))}
    >
      Add source
    </Button>
  </div>
  <p class="muted">
    Where this game's achievement files are. Tokens such as <span class="mono">{'{InstallDir}'}</span>
    and <span class="mono">%APPDATA%</span> are filled in per computer; a <span class="mono">*</span> may
    stand for one folder name.
  </p>
  <ul>
    {#each sources as _, index (index)}
      <AchievementSourceRow
        {gameId}
        bind:rule={sources[index]}
        {formats}
        {index}
        onremove={() => sources.splice(index, 1)}
      />
    {:else}
      <li class="muted">No sources. Achievements come only from the game's own calls.</li>
    {/each}
  </ul>
  {#if error}
    <p class="error" role="alert">{error.message} ({error.code})</p>
  {/if}
</Card>

<style>
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
  }

  .error {
    margin-top: 0.5rem;
    color: var(--status-error);
    overflow-wrap: anywhere;
  }
</style>
