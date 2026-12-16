<script module lang="ts">
  export type MenuEntry = { id: string; label: string; danger?: boolean; disabled?: boolean };
</script>

<script lang="ts">
  import { tick } from 'svelte';
  import Ellipsis from 'lucide-svelte/icons/ellipsis';
  import Button from '../../ui/Button.svelte';

  type Props = {
    /** Names the menu for assistive tech: "Actions for Google Drive". */
    label: string;
    entries: MenuEntry[];
    onpick: (id: string) => void;
  };

  let { label, entries, onpick }: Props = $props();

  let trigger = $state<HTMLElement>();
  let menu = $state<HTMLElement>();
  let place = $state({ top: 0, right: 0 });

  const items = () => [...(menu?.querySelectorAll<HTMLElement>('[role="menuitem"]:not(:disabled)') ?? [])];

  // The menu lives in the top layer, so the card around the row cannot clip it.
  async function open(): Promise<void> {
    if (!trigger || !menu) return;
    const box = trigger.getBoundingClientRect();
    place = { top: box.bottom + 4, right: window.innerWidth - box.right };
    menu.showPopover();
    await tick();
    items()[0]?.focus();
  }

  function pick(id: string): void {
    menu?.hidePopover();
    onpick(id);
  }

  function onkeydown(event: KeyboardEvent): void {
    const all = items();
    const at = all.indexOf(document.activeElement as HTMLElement);
    let next: number | null = null;
    if (event.key === 'ArrowDown') next = (at + 1) % all.length;
    else if (event.key === 'ArrowUp') next = (at - 1 + all.length) % all.length;
    else if (event.key === 'Home') next = 0;
    else if (event.key === 'End') next = all.length - 1;
    if (next === null) return;
    event.preventDefault();
    all[next]?.focus();
  }
</script>

<span bind:this={trigger} class="anchor">
  <Button
    size="sm"
    variant="ghost"
    icon={Ellipsis}
    aria-label={label}
    aria-haspopup="menu"
    onclick={() => void open()}
  />
</span>
<!-- svelte-ignore a11y_no_noninteractive_element_interactions (the menu keys move between its items) -->
<div
  bind:this={menu}
  popover="auto"
  role="menu"
  aria-label={label}
  tabindex="-1"
  {onkeydown}
  style:top="{place.top}px"
  style:right="{place.right}px"
>
  {#each entries as entry (entry.id)}
    <button
      type="button"
      role="menuitem"
      class={['item', entry.danger && 'danger']}
      disabled={entry.disabled}
      onclick={() => pick(entry.id)}
    >
      {entry.label}
    </button>
  {/each}
</div>

<style>
  .anchor {
    display: inline-flex;
  }

  [popover] {
    position: fixed;
    inset: auto;
    margin: 0;
    min-width: 12rem;
    padding: 0.25rem;
    background: var(--bg-elevated);
    color: var(--text-primary);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    box-shadow: 0 8px 24px var(--shadow-color);
  }

  [popover]:popover-open {
    display: grid;
  }

  .item {
    padding: 0.4375rem 0.625rem;
    border-radius: calc(var(--radius-base) * 0.75);
    text-align: left;
  }

  .item:hover:enabled,
  .item:focus-visible {
    background: var(--bg-hover);
  }

  .danger {
    color: var(--status-error);
  }
</style>
