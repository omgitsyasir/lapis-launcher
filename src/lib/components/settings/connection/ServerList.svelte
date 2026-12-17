<script lang="ts">
  import X from 'lucide-svelte/icons/x';
  import { MAX_ENTRIES, maskEntry, normalizeList, type EntryCheck } from '../../../connection-logic';
  import Notice from '../../patterns/Notice.svelte';
  import Button from '../../ui/Button.svelte';

  type Props = {
    /** Names the controls for assistive tech, e.g. "STUN server". */
    label: string;
    items: string[];
    check: EntryCheck;
    placeholder: string;
    /** Shown while the list is empty. */
    emptyNote?: string;
    /** An extra button after Add, e.g. Reset to defaults. */
    resetLabel?: string;
    onreset?: () => void;
  };

  let { label, items = $bindable(), check, placeholder, emptyNote, resetLabel, onreset }: Props = $props();

  let text = $state('');
  let candidate = $derived(text.trim());
  let problem = $derived.by(() => {
    if (!candidate) return null;
    const found = check(candidate);
    if (found) return `This ${found}.`;
    if (normalizeList(items).some((item) => item.toLowerCase() === candidate.toLowerCase())) {
      return 'This is already in the list.';
    }
    return items.length >= MAX_ENTRIES ? `At most ${MAX_ENTRIES} entries are allowed.` : null;
  });

  function add(): void {
    if (!candidate || problem) return;
    items = [...items, candidate];
    text = '';
  }
</script>

<div class="list">
  {#if items.length === 0 && emptyNote}
    <p class="muted">{emptyNote}</p>
  {:else}
    <ul>
      {#each items as item, at (item)}
        <li>
          <span class="mono entry">{maskEntry(item)}</span>
          <Button
            size="sm"
            variant="ghost"
            icon={X}
            aria-label="Remove {label} {maskEntry(item)}"
            onclick={() => (items = items.filter((_, index) => index !== at))}
          />
        </li>
      {/each}
    </ul>
  {/if}
  <form
    onsubmit={(event) => {
      event.preventDefault();
      add();
    }}
  >
    <input
      bind:value={text}
      {placeholder}
      aria-label="Add a {label}"
      aria-invalid={problem ? 'true' : undefined}
      autocomplete="off"
      spellcheck="false"
    />
    <Button type="submit" disabled={!candidate || problem !== null}>Add</Button>
    {#if resetLabel && onreset}<Button onclick={onreset}>{resetLabel}</Button>{/if}
  </form>
  {#if problem}<Notice tone="error" role="status">{problem}</Notice>{/if}
</div>

<style>
  .list {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: 0.875rem var(--space-4);
    border-top: 1px solid var(--border-subtle);
  }

  ul {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding: var(--space-1) 0;
  }

  .entry {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  form {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  input {
    flex: 1 1 14rem;
    min-width: 0;
  }
</style>
