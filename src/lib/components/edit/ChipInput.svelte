<script lang="ts">
  import Plus from 'lucide-svelte/icons/plus';
  import X from 'lucide-svelte/icons/x';
  import { addChip } from '../../edit-fields';
  import Button from '../ui/Button.svelte';

  type Props = { id: string; label: string; value: string[] | null; provider: string[] };

  // `null` is "no override": the provider's list shows, and the first edit starts from it.
  let { id, label, value = $bindable(), provider }: Props = $props();

  let text = $state('');
  let shown = $derived(value ?? provider);

  function add(): void {
    value = addChip(shown, text);
    text = '';
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== 'Enter') return;
    event.preventDefault();
    add();
  }
</script>

<div class="chips">
  {#if shown.length}
    <ul aria-label={label}>
      {#each shown as item (item)}
        <li class={['chip', value === null && 'inherited']}>
          {item}
          <button
            type="button"
            aria-label="Remove {item}"
            onclick={() => (value = shown.filter((other) => other !== item))}
          >
            <X size="0.875rem" strokeWidth={1.5} aria-hidden="true" />
          </button>
        </li>
      {/each}
    </ul>
  {/if}
  <div class="add">
    <input {id} type="text" bind:value={text} placeholder="Add {label.toLowerCase()}" {onkeydown} />
    <Button icon={Plus} aria-label="Add {label.toLowerCase()}" disabled={!text.trim()} onclick={add} />
  </div>
</div>

<style>
  .chips {
    display: grid;
    gap: 0.375rem;
  }

  ul {
    display: flex;
    flex-wrap: wrap;
    gap: 0.25rem;
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: 0.25rem;
    padding: 0.0625rem 0.25rem 0.0625rem 0.5rem;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: var(--accent-soft);
    font-size: 0.8125rem;
  }

  .inherited {
    border-color: var(--border-subtle);
    background: var(--bg-surface);
    color: var(--text-muted);
  }

  .chip button {
    display: inline-flex;
    padding: 0.125rem;
    border-radius: 999px;
    color: var(--text-secondary);
  }

  .chip button:hover {
    background: var(--bg-hover);
  }

  .add {
    display: flex;
    gap: 0.375rem;
  }

  .add input {
    flex: 1;
    min-width: 0;
  }
</style>
