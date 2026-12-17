<script lang="ts">
  import { previewModel } from '../../discord-preview';
  import type { DiscordSettings } from '../../discord-types';
  import { discord } from '../../stores/discord.svelte';
  import { library } from '../../stores/library.svelte';
  import MemberLine from './MemberLine.svelte';
  import PresencePreview from './PresencePreview.svelte';

  /** The settings in force, for the defaults or for the game being edited. */
  let { settings, pick = true }: { settings: DiscordSettings; pick?: boolean } = $props();

  const model = $derived(previewModel(settings, discord.sample, discord.presence));
</script>

<div class="pane">
  <p class="muted">Live preview</p>
  {#if pick && library.games.length > 0}
    <label class="pick">
      <span class="hint">Preview with</span>
      <select value={discord.sampleId ?? ''} onchange={(event) => void discord.pick(event.currentTarget.value)}>
        {#each library.games as game (game.id)}
          <option value={game.id}>{game.title}</option>
        {/each}
      </select>
    </label>
  {/if}
  <PresencePreview {model} />
  <MemberLine {model} />
</div>

<style>
  .pane {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .pick {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
</style>
