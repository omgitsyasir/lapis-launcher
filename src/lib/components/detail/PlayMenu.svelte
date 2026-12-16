<script lang="ts">
  import { tick } from 'svelte';
  import ChevronDown from 'lucide-svelte/icons/chevron-down';
  import Button from '../ui/Button.svelte';

  /** More ways to start the game; `onprivate` launches it with Discord showing nothing. */
  let { onprivate }: { onprivate: () => void } = $props();

  let root = $state<HTMLElement>();
  let menu = $state<HTMLElement>();
  let open = $state(false);

  const trigger = () => root?.querySelector<HTMLElement>('button[aria-haspopup]');
  const entries = () => [...(menu?.querySelectorAll<HTMLElement>('[role="menuitem"]') ?? [])];

  async function toggle(): Promise<void> {
    open = !open;
    if (open) {
      await tick();
      entries()[0]?.focus();
    }
  }

  function close(refocus = true): void {
    open = false;
    if (refocus) trigger()?.focus();
  }

  function choose(): void {
    close();
    onprivate();
  }

  function onkeydown(event: KeyboardEvent): void {
    if (!open) return;
    const all = entries();
    const at = all.indexOf(document.activeElement as HTMLElement);
    let next: number | null = null;
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      close();
      return;
    }
    if (event.key === 'ArrowDown') next = (at + 1) % all.length;
    else if (event.key === 'ArrowUp') next = (at - 1 + all.length) % all.length;
    else if (event.key === 'Home') next = 0;
    else if (event.key === 'End') next = all.length - 1;
    else if (event.key === 'Tab') return close(false);
    if (next === null) return;
    event.preventDefault();
    all[next]?.focus();
  }

  function onoutside(event: PointerEvent): void {
    if (open && root && !root.contains(event.target as Node)) close(false);
  }
</script>

<svelte:window onpointerdown={onoutside} />

<!-- svelte-ignore a11y_no_static_element_interactions (the menu keys are handled for its items) -->
<div class="root" bind:this={root} {onkeydown}>
  <Button
    icon={ChevronDown}
    aria-label="More ways to play"
    aria-haspopup="menu"
    aria-expanded={open}
    onclick={() => void toggle()}
  />
  {#if open}
    <div class="menu" role="menu" aria-label="More ways to play" bind:this={menu}>
      <button type="button" role="menuitem" class="item" tabindex="-1" onclick={choose}>
        <span>Play privately</span>
        <span class="hint">Discord shows nothing for this run.</span>
      </button>
    </div>
  {/if}
</div>

<style>
  .root {
    position: relative;
  }

  .menu {
    position: absolute;
    top: calc(100% + 0.25rem);
    left: 0;
    z-index: 20;
    display: grid;
    min-width: 15rem;
    padding: 0.25rem;
    background: var(--bg-elevated);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    box-shadow: 0 8px 24px var(--shadow-color);
  }

  .item {
    display: grid;
    gap: var(--space-1);
    padding: 0.4375rem 0.625rem;
    border-radius: calc(var(--radius-base) * 0.75);
    text-align: left;
  }

  .item:hover,
  .item:focus-visible {
    background: var(--bg-hover);
  }
</style>
