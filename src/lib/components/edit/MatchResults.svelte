<script lang="ts">
  import { candidateLabel } from '../../metadata-match';
  import type { Candidate } from '../../search-types';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Button from '../ui/Button.svelte';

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
  <EmptyState status text={`No Steam games match "${searched}".`} />
{:else}
  <ul>
    {#each results as candidate (candidate.canonicalId)}
      {@const block = blockOf(candidate)}
      <li>
        <Button
          variant="ghost"
          size="sm"
          class={selected === candidate.canonicalId ? 'match selected' : 'match'}
          aria-pressed={selected === undefined ? undefined : selected === candidate.canonicalId}
          disabled={block !== null || disabled}
          onclick={() => onpick(candidate)}
        >
          <span>{candidateLabel(candidate)}</span>
          {#if block}
            <span class="hint">{block}</span>
          {:else if candidate.shortDescription}
            <span class="hint">{candidate.shortDescription}</span>
          {/if}
        </Button>
      </li>
    {/each}
  </ul>
{/if}

<style>
  ul {
    display: grid;
    gap: var(--space-1);
    max-height: 16rem;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  ul :global(.match) {
    display: grid;
    justify-content: stretch;
    gap: 0.125rem;
    width: 100%;
    min-height: 0;
    padding: var(--space-2) var(--space-3);
    text-align: left;
    white-space: normal;
    background: var(--bg-surface);
    border-color: var(--border-subtle);
  }

  ul :global(.match:hover:enabled) {
    background: var(--bg-hover);
  }

  ul :global(.match.selected) {
    background: var(--accent-soft);
    border-color: var(--border-strong);
  }

  ul :global(.match:disabled) {
    opacity: 0.6;
  }
</style>
