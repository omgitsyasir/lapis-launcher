<script lang="ts">
  import ChevronDown from 'lucide-svelte/icons/chevron-down';
  import ChevronUp from 'lucide-svelte/icons/chevron-up';
  import X from 'lucide-svelte/icons/x';
  import type { GameLink } from '../../user-types';
  import Button from '../ui/Button.svelte';

  type Props = {
    link: GameLink;
    index: number;
    count: number;
    onmove: (by: -1 | 1) => void;
    onremove: () => void;
  };

  let { link = $bindable(), index, count, onmove, onremove }: Props = $props();
</script>

<li class="row">
  <input bind:value={link.label} type="text" placeholder="Label" aria-label="Link {index + 1} label" />
  <input bind:value={link.url} type="text" placeholder="https://…" aria-label="Link {index + 1} URL" />
  <Button
    variant="ghost"
    icon={ChevronUp}
    aria-label="Move link {index + 1} up"
    disabled={index === 0}
    onclick={() => onmove(-1)}
  />
  <Button
    variant="ghost"
    icon={ChevronDown}
    aria-label="Move link {index + 1} down"
    disabled={index === count - 1}
    onclick={() => onmove(1)}
  />
  <Button variant="ghost" icon={X} aria-label="Delete link {index + 1}" onclick={onremove} />
</li>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 0.375rem;
  }

  .row input:first-child {
    flex: 0 1 14rem;
    min-width: 0;
  }

  .row input:nth-child(2) {
    flex: 1;
    min-width: 0;
  }
</style>
