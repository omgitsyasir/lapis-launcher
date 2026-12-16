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
    <p class="muted">Suggestions are unavailable: {problem}</p>
  {:else if suggestions}
    {#each sources(suggestions) as line (line)}
      <p class="muted small">{line}</p>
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
          <span class="muted small">{row.kind} · {row.os} · {PROVIDERS[row.provider]}{row.reason ? ` · ${row.reason}` : ''}</span>
        </span>
        <Pill tone={row.exists ? 'installed' : 'warn'}>{row.exists ? 'Exists' : 'Not found'}</Pill>
      </label>
    {/each}
    {#if rows.length}
      <p class="muted small">Ticked rows are added as save rules.</p>
    {/if}
  {/if}
</fieldset>

<style>
  fieldset {
    display: grid;
    gap: 0.5rem;
    margin: 0;
    padding: 0.75rem;
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
  }

  legend {
    padding: 0 0.25rem;
    font-weight: 600;
  }

  .row {
    display: flex;
    align-items: flex-start;
    gap: 0.5rem;
  }

  .body {
    display: grid;
    flex: 1;
    min-width: 0;
  }

  .path {
    overflow-wrap: anywhere;
  }

  .small {
    font-size: 0.8125rem;
  }

  input[type='checkbox'] {
    margin-top: 0.25rem;
    accent-color: var(--accent);
  }
</style>
