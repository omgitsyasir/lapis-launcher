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
          <Button
            variant="ghost"
            size="sm"
            icon={X}
            aria-label="Remove {item}"
            onclick={() => (value = shown.filter((other) => other !== item))}
          />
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
    gap: var(--space-2);
  }

  ul {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: 0 var(--space-1) 0 var(--space-2);
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: var(--accent-soft);
    font-size: var(--text-sm);
  }

  .inherited {
    border-color: var(--border-subtle);
    background: var(--bg-surface);
    color: var(--text-muted);
  }

  .chip :global(.button) {
    min-height: 1.5rem;
    border-radius: 999px;
    color: var(--text-secondary);
  }

  .add {
    display: flex;
    gap: var(--space-2);
  }

  .add input {
    flex: 1;
    min-width: 0;
  }
</style>
