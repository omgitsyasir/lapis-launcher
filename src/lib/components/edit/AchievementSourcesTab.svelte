<script lang="ts">
  import Plus from 'lucide-svelte/icons/plus';
  import { onMount } from 'svelte';
  import { api, toEngineError } from '../../api';
  import { blankSource, MAX_SOURCES } from '../../achievement-source-logic';
  import type { AchievementFormat, AchievementSource } from '../../achievement-types';
  import type { EngineError } from '../../types';
  import Button from '../ui/Button.svelte';
  import { TOKEN_HELP } from '../../path-help';
  import Card from '../ui/Card.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Notice from '../patterns/Notice.svelte';
  import SectionHeader from '../patterns/SectionHeader.svelte';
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
  <SectionHeader
    title="Achievement sources"
    description="Where this game's achievement files are. {TOKEN_HELP} A * may stand for one folder name."
  >
    {#snippet actions()}
      <Button
        size="sm"
        icon={Plus}
        disabled={sources.length >= MAX_SOURCES || formats.length === 0}
        onclick={() => sources.push(blankSource(formats))}
      >
        Add source
      </Button>
    {/snippet}
  </SectionHeader>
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
      <EmptyState as="li" text="No achievement sources. Achievements come only from the game's own calls." />
    {/each}
  </ul>
  {#if error}
    <Notice tone="error" {error} />
  {/if}
</Card>
