<script lang="ts">
  import { candidateLabel } from '../../metadata-match';
  import type { Candidate } from '../../search-types';

  type Props = {
    results: Candidate[];
    /** The query these came from, for the no-results line. */
    searched: string;
    /** Why a candidate cannot be picked, or null. */
    blockOf: (candidate: Candidate) => string | null;
    disabled?: boolean;
    /** Canonical id of the picked candidate, when the list is a selection. */
    selected?: string;
    onpick: (candidate: Candidate) => void;
  };

  let { results, searched, blockOf, disabled = false, selected, onpick }: Props = $props();
</script>

{#if results.length === 0}
  <p class="muted" role="status">No Steam games match "{searched}".</p>
{:else}
  <ul>
    {#each results as candidate (candidate.canonicalId)}
      {@const block = blockOf(candidate)}
      <li>
        <button
          type="button"
          class:selected={selected === candidate.canonicalId}
          aria-pressed={selected === undefined ? undefined : selected === candidate.canonicalId}
          disabled={block !== null || disabled}
          onclick={() => onpick(candidate)}
        >
          <span>{candidateLabel(candidate)}</span>
          {#if block}
            <span class="muted">{block}</span>
          {:else if candidate.shortDescription}
            <span class="muted">{candidate.shortDescription}</span>
          {/if}
        </button>
      </li>
    {/each}
  </ul>
{/if}

<style>
  ul {
    display: grid;
    gap: 0.25rem;
    max-height: 16rem;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  button {
    display: grid;
    gap: 0.125rem;
    width: 100%;
    padding: 0.5rem 0.75rem;
    text-align: left;
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: calc(var(--radius-base) * 0.75);
  }

  button:hover:enabled {
    background: var(--bg-hover);
  }

  button.selected {
    background: var(--accent-soft);
    border-color: var(--border-strong);
  }

  button:disabled {
    opacity: 0.6;
  }
</style>
