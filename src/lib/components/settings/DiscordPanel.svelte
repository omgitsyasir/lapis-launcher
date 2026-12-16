<script lang="ts">
  import { discordProblemText } from '../../discord-errors';
  import type { DiscordForm } from '../../discord-types';
  import { discord } from '../../stores/discord.svelte';
  import DiscordSections from '../discord/DiscordSections.svelte';
  import Notice from '../patterns/Notice.svelte';

  // The defaults apply on change; the preview beside this panel shows them live.
  const form: DiscordForm = {
    mode: 'defaults',
    get settings() { return discord.defaults; },
    get defaults() { return discord.defaults; },
    overrides: {},
    get tags() { return discord.tags; },
    get collections() { return discord.collections; },
    set: (key, value) => discord.saveDefaults({ ...discord.defaults, [key]: value }),
    reset: () => {},
  };

  $effect(() => {
    if (!discord.loaded) void discord.load();
  });
</script>

<p class="hint intro">What your Discord profile shows while you play. A game can override any of this in Edit Game.</p>
{#if discord.problem}
  <Notice tone="warn" boxed>{discordProblemText(discord.problem)}</Notice>
{/if}
{#if discord.error}
  <Notice tone="error" error={discord.error}>Discord settings were not saved.</Notice>
{/if}
<DiscordSections {form} />

<style>
  .intro {
    margin-bottom: var(--space-5);
  }
</style>
