<script lang="ts">
  import Database from 'lucide-svelte/icons/database';
  import ListVideo from 'lucide-svelte/icons/list-video';
  import { formatArgs } from '../../launch-args';
  import type { GameDetails } from '../../media-types';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Pill from '../ui/Pill.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';

  // What the store lists for the game, read-only: where it keeps saves, or how it launches.
  type Props = { details: GameDetails; kind: 'saves' | 'launch' };

  let { details, kind }: Props = $props();
</script>

{#if kind === 'saves'}
  <div class="block">
    <SettingsRow
      icon={Database}
      title="Store save locations"
      description="Where the store says this game keeps its saves. Shown for reference."
    >
      {#snippet control()}<span></span>{/snippet}
    </SettingsRow>
    <ul>
      {#each details.saveRules as rule}
        <li>
          <p class="mono">{rule.location}/{rule.pattern}</p>
          <p class="hint">
            {rule.recursive ? 'Includes subfolders' : 'This folder only'}
            {rule.platforms ? ` · ${rule.platforms}` : ''}
          </p>
          {#each rule.overrides as other}
            <p class="hint">{other.os}: <span class="mono">{other.location}/{rule.pattern}</span></p>
          {/each}
        </li>
      {:else}
        <EmptyState as="li" text="The store lists no save rules." />
      {/each}
    </ul>
  </div>
{:else if details.launchProfiles.length}
  <div class="block">
    <SettingsRow
      icon={ListVideo}
      title="Store launch profiles"
      description="The ways the store starts this game. Shown for reference."
    >
      {#snippet control()}<span></span>{/snippet}
    </SettingsRow>
    <ul>
      {#each details.launchProfiles as profile, index (profile.name)}
        <li>
          <p>
            {profile.name}
            {#if index === 0}<Pill>Primary</Pill>{/if}
            {#if profile.requiresDlc}<Pill tone="warn">Requires DLC</Pill>{/if}
          </p>
          <p class="mono hint">{[profile.executable, formatArgs(profile.arguments)].filter(Boolean).join(' ')}</p>
        </li>
      {/each}
    </ul>
  </div>
{/if}

<style>
  .block:not(:first-child) {
    border-top: 1px solid var(--border-subtle);
  }

  li,
  ul > :global(.muted) {
    padding: var(--space-2) var(--space-4);
    border-top: 1px solid var(--border-subtle);
    overflow-wrap: anywhere;
  }
</style>
