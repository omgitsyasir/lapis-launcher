<script lang="ts">
  import { untrack } from 'svelte';
  import ChevronLeft from 'lucide-svelte/icons/chevron-left';
  import ChevronRight from 'lucide-svelte/icons/chevron-right';
  import X from 'lucide-svelte/icons/x';
  import type { Screenshot } from '../../media-types';
  import Button from '../ui/Button.svelte';

  type Props = { shots: Screenshot[]; start: number; onclose: () => void };

  let { shots, start, onclose }: Props = $props();

  let index = $state(untrack(() => start));

  const step = (by: number) => (index = (index + by + shots.length) % shots.length);

  function show(dialog: HTMLDialogElement): () => void {
    const opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    dialog.showModal();
    return () => {
      if (dialog.open) dialog.close();
      opener?.focus();
    };
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key === 'ArrowLeft') step(-1);
    else if (event.key === 'ArrowRight') step(1);
    else return;
    event.preventDefault();
  }
</script>

<dialog {@attach show} {onclose} {onkeydown} aria-label="Screenshots">
  <img src={shots[index]?.full} alt="Screenshot {index + 1} of {shots.length}" />
  <div class="controls">
    <Button icon={ChevronLeft} aria-label="Previous screenshot" onclick={() => step(-1)} />
    <span class="mono" aria-live="polite">{index + 1} / {shots.length}</span>
    <Button icon={ChevronRight} aria-label="Next screenshot" onclick={() => step(1)} />
    <Button icon={X} aria-label="Close screenshots" onclick={onclose} />
  </div>
</dialog>

<style>
  dialog {
    max-width: calc(100vw - 2rem);
    max-height: calc(100vh - 2rem);
    margin: auto;
    padding: 0.75rem;
    background: var(--bg-elevated);
    color: var(--text-primary);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
  }

  dialog::backdrop {
    background: var(--scrim);
  }

  img {
    max-width: 100%;
    max-height: calc(100vh - 8rem);
    margin: auto;
  }

  .controls {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.75rem;
    margin-top: 0.75rem;
  }
</style>
