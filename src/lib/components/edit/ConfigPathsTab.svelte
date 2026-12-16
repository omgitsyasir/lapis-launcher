<script lang="ts">
  import Plus from 'lucide-svelte/icons/plus';
  import { blankConfigPath, MAX_CONFIG_PATHS } from '../../config-path-logic';
  import type { ConfigPathRule } from '../../config-path-types';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import ConfigPathRow from './ConfigPathRow.svelte';

  type Props = { gameId: string; running?: boolean; rules: ConfigPathRule[] };

  // The list is the caller's draft; the caller saves it.
  let { gameId, running = false, rules = $bindable() }: Props = $props();
</script>

<Card>
  <div class="head">
    <h2>Config files</h2>
    <Button
      size="sm"
      icon={Plus}
      disabled={rules.length >= MAX_CONFIG_PATHS}
      onclick={() => rules.push(blankConfigPath())}
    >
      Add path
    </Button>
  </div>
  <p class="muted">
    Where this game keeps its settings. Tokens such as <span class="mono">{'{InstallDir}'}</span>
    and <span class="mono">%APPDATA%</span> are filled in per computer; a <span class="mono">*</span> may
    stand for part of a file name.
  </p>
  {#if running}
    <p class="muted">Close the game to save config path changes.</p>
  {/if}
  <ul>
    {#each rules as _, index (index)}
      <ConfigPathRow {gameId} bind:rule={rules[index]} {index} onremove={() => rules.splice(index, 1)} />
    {:else}
      <li class="muted">No config paths.</li>
    {/each}
  </ul>
</Card>

<style>
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
  }
</style>
