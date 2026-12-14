<script lang="ts">
  import { formatArgs } from '../../launch-args';
  import type { GameView } from '../../game';
  import type { GameDetails } from '../../media-types';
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
    <h2>Save locations</h2>
    <ul>
      {#each details.saveRules as rule}
        <li>
          <p class="mono">{rule.location}/{rule.pattern}</p>
          <p class="muted">
            {rule.recursive ? 'Includes subfolders' : 'This folder only'}
            {rule.platforms ? ` · ${rule.platforms}` : ''}
          </p>
          {#each rule.overrides as other}
            <p class="muted">{other.os}: <span class="mono">{other.location}/{rule.pattern}</span></p>
          {/each}
        </li>
      {:else}
        <li class="muted">The store lists no save rules.</li>
      {/each}
    </ul>
  </Card>
  {#if details.launchProfiles.length}
    <Card>
      <h2>Launch profiles</h2>
      <ul>
        {#each details.launchProfiles as profile, index (profile.name)}
          <li>
            <p>
              {profile.name}
              {#if index === 0}<Pill>Primary</Pill>{/if}
              {#if profile.requiresDlc}<Pill tone="warn">Requires DLC</Pill>{/if}
            </p>
            <p class="mono muted">{[profile.executable, formatArgs(profile.arguments)].filter(Boolean).join(' ')}</p>
          </li>
        {/each}
      </ul>
    </Card>
  {/if}
{/if}

<style>
  h2 {
    margin-bottom: 0.5rem;
  }

  li {
    padding: 0.5rem 0;
    border-top: 1px solid var(--border-subtle);
    overflow-wrap: anywhere;
  }
</style>
