<script lang="ts">
  import Plus from 'lucide-svelte/icons/plus';
  import { blankConfigPath, MAX_CONFIG_PATHS } from '../../config-path-logic';
  import type { ConfigPathRule } from '../../config-path-types';
  import Button from '../ui/Button.svelte';
  import { TOKEN_HELP } from '../../path-help';
  import Card from '../ui/Card.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import SectionHeader from '../patterns/SectionHeader.svelte';
  import ConfigPathRow from './ConfigPathRow.svelte';

  type Props = { gameId: string; running?: boolean; rules: ConfigPathRule[] };

  // The list is the caller's draft; the caller saves it.
  let { gameId, running = false, rules = $bindable() }: Props = $props();
</script>

<Card>
  <SectionHeader
    title="Config files"
    description="Where this game keeps its settings. {TOKEN_HELP} A * may stand for part of a file name."
  >
    {#snippet actions()}
      <Button
        size="sm"
        icon={Plus}
        disabled={rules.length >= MAX_CONFIG_PATHS}
        onclick={() => rules.push(blankConfigPath())}
      >
        Add file
      </Button>
    {/snippet}
  </SectionHeader>
  {#if running}
    <p class="hint">Close the game to save config file changes.</p>
  {/if}
  <ul>
    {#each rules as _, index (index)}
      <ConfigPathRow {gameId} bind:rule={rules[index]} {index} onremove={() => rules.splice(index, 1)} />
    {:else}
      <EmptyState as="li" text="No config files." />
    {/each}
  </ul>
</Card>
