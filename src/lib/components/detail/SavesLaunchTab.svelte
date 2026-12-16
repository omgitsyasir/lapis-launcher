<script lang="ts">
  import { formatArgs } from '../../launch-args';
  import type { GameView } from '../../game';
  import type { GameDetails } from '../../media-types';
  import EmptyState from '../patterns/EmptyState.svelte';
  import SectionHeader from '../patterns/SectionHeader.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import ActionsEditor from './ActionsEditor.svelte';
  import EmulatorSection from './EmulatorSection.svelte';
  import ProcessorSection from './ProcessorSection.svelte';
  import SavePanel from './SavePanel.svelte';
  import SaveRulesEditor from './SaveRulesEditor.svelte';

  let { game, details }: { game: GameView; details: GameDetails | null } = $props();
</script>

<ProcessorSection {game} />
<EmulatorSection {game} />
<SavePanel {game} />
<ActionsEditor {game} />
<SaveRulesEditor {game} />
{#if details}
  <Card>
    <SectionHeader title="Save locations" />
    <ul>
      {#each details.saveRules as rule}
        <li class="list-row">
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
  </Card>
  {#if details.launchProfiles.length}
    <Card>
      <SectionHeader title="Launch profiles" />
      <ul>
        {#each details.launchProfiles as profile, index (profile.name)}
          <li class="list-row">
            <p>
              {profile.name}
              {#if index === 0}<Pill>Primary</Pill>{/if}
              {#if profile.requiresDlc}<Pill tone="warn">Requires DLC</Pill>{/if}
            </p>
            <p class="mono hint">{[profile.executable, formatArgs(profile.arguments)].filter(Boolean).join(' ')}</p>
          </li>
        {/each}
      </ul>
    </Card>
  {/if}
{/if}

<style>
  ul {
    margin-top: var(--space-2);
  }

  li {
    overflow-wrap: anywhere;
  }
</style>
