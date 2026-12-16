<script lang="ts">
  import { suggestionRows } from '../../auto-detect';
  import type { SaveSuggestions } from '../../compat-types';
  import Pill from '../ui/Pill.svelte';

  type Props = {
    suggestions: SaveSuggestions | null;
    /** Why there are none, when the lookup failed. */
    problem: string | null;
    picked: number[];
  };

  let { suggestions, problem, picked = $bindable() }: Props = $props();

  let rows = $derived(suggestionRows(suggestions));
  const matched = (by: 'steamAppId' | 'storeId' | 'title'): string =>
    by === 'steamAppId' ? 'Steam app id' : by === 'storeId' ? 'Steam id' : 'title';
  const PROVIDERS = { pcgamingwiki: 'PCGamingWiki', ludusavi: 'Ludusavi manifest' };
  const sources = (s: SaveSuggestions): string[] => {
    const lines: string[] = [];
    if (s.source) lines.push(`From PCGamingWiki: ${s.source.page} (matched by ${matched(s.source.matchedBy)})`);
    if (s.manifest) lines.push(`From the Ludusavi manifest: ${s.manifest.title} (matched by ${matched(s.manifest.matchedBy)})`);
    return lines.length ? lines : ['No PCGamingWiki page or Ludusavi manifest entry found'];
  };

  function toggle(index: number, on: boolean): void {
    picked = on ? [...picked.filter((item) => item !== index), index] : picked.filter((item) => item !== index);
  }
</script>

<fieldset>
  <legend>Save locations</legend>
  {#if problem}
    <p class="hint">Suggestions are unavailable: {problem}</p>
  {:else if suggestions}
    {#each sources(suggestions) as line (line)}
      <p class="hint">{line}</p>
    {/each}
    {#each rows as row (row.index)}
      <label class="row">
        <input
          type="checkbox"
          checked={picked.includes(row.index)}
          disabled={!row.selectable}
          onchange={(event) => toggle(row.index, event.currentTarget.checked)}
        />
        <span class="body">
          <span class="mono path">{row.label}</span>
          <span class="hint">{row.kind} · {row.os} · {PROVIDERS[row.provider]}{row.reason ? ` · ${row.reason}` : ''}</span>
        </span>
        <Pill tone={row.exists ? 'installed' : 'warn'}>{row.exists ? 'Exists' : 'Not found'}</Pill>
      </label>
    {/each}
    {#if rows.length}
      <p class="hint">Ticked rows are added as save rules.</p>
    {/if}
  {/if}
</fieldset>

<style>
  fieldset {
    display: grid;
    gap: var(--space-2);
    margin: 0;
    padding: var(--space-3);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
  }

  legend {
    padding: 0 var(--space-1);
    font-family: var(--font-heading);
    font-size: 0.9375rem;
    font-weight: 600;
    line-height: 1.2;
  }

  .row {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
  }

  .body {
    display: grid;
    flex: 1;
    min-width: 0;
  }

  .path {
    overflow-wrap: anywhere;
  }

  input[type='checkbox'] {
    margin-top: var(--space-1);
  }
</style>
